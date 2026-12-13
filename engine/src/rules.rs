//! Small, deterministic, review-only category rules stored with a workspace journal.
use crate::{suggest, CATEGORIES};
use rusqlite::{params,Connection};
use serde::{Deserialize,Serialize};
use std::path::Path;
use uuid::Uuid;

#[derive(Clone,Serialize)]
pub struct Rule { pub id:String, pub name:String, pub contains:String, pub extension:String, pub category:String }
#[derive(Deserialize)]
pub struct RuleInput { pub name:String, pub contains:String, pub extension:String, pub category:String }
#[derive(Deserialize)]
pub struct RuleDelete { pub id:String }
#[derive(Deserialize)]
pub struct RuleMove { pub id:String, pub direction:String }

pub fn list(db:&Connection)->Result<Vec<Rule>,String>{
    let mut stmt=db.prepare("SELECT id,name,contains,extension,category FROM rules ORDER BY COALESCE((SELECT priority FROM rule_order WHERE rule_id=rules.id),rowid) ASC, rowid ASC").map_err(|e|e.to_string())?;
    let rows=stmt.query_map([],|r|Ok(Rule{id:r.get(0)?,name:r.get(1)?,contains:r.get(2)?,extension:r.get(3)?,category:r.get(4)?})).map_err(|e|e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;
    Ok(rows)
}
pub fn add(db:&Connection,input:RuleInput)->Result<usize,String>{
    let name=input.name.trim();let contains=input.contains.trim();let extension=input.extension.trim().trim_start_matches('.').to_ascii_lowercase();
    if name.is_empty()||name.chars().count()>80||name.chars().any(char::is_control){return Err("Enter a rule name of up to 80 characters.".into())}
    if contains.chars().count()>100||contains.chars().any(char::is_control){return Err("File-name text must be at most 100 characters.".into())}
    if !extension.is_empty()&&(extension.len()>16||!extension.bytes().all(|c|c.is_ascii_alphanumeric())){return Err("Enter a file extension such as pdf or jpg.".into())}
    if contains.is_empty()&&extension.is_empty(){return Err("Add file-name text or a file extension.".into())}
    if !CATEGORIES.contains(&input.category.as_str()){return Err("Choose an available destination category.".into())}
    let count:i64=db.query_row("SELECT COUNT(*) FROM rules",[],|r|r.get(0)).map_err(|e|e.to_string())?;
    if count>=100{return Err("This folder supports up to 100 rules.".into())}
    let tx=db.unchecked_transaction().map_err(|e|e.to_string())?;
    let id=Uuid::new_v4().to_string();
    let n=tx.execute("INSERT INTO rules(id,name,contains,extension,category) VALUES(?1,?2,?3,?4,?5)",params![id,name,contains,extension,input.category]).map_err(|e|e.to_string())?;
    tx.execute("INSERT INTO rule_order(rule_id,priority) SELECT ?1,COALESCE(MAX(priority),0)+1 FROM rule_order",params![id]).map_err(|e|e.to_string())?;
    tx.commit().map_err(|e|e.to_string())?;Ok(n)
}
pub fn remove(db:&Connection,id:&str)->Result<usize,String>{
    if id.len()>64{return Err("Invalid rule.".into())}
    let tx=db.unchecked_transaction().map_err(|e|e.to_string())?;
    let n=tx.execute("DELETE FROM rules WHERE id=?1",params![id]).map_err(|e|e.to_string())?;
    tx.execute("DELETE FROM rule_order WHERE rule_id=?1",params![id]).map_err(|e|e.to_string())?;
    tx.commit().map_err(|e|e.to_string())?;Ok(n)
}
pub fn suggest_for(db:&Connection,path:&Path)->Result<(String,String,String),String>{
    let (mut category,name,mut why)=suggest(path);
    let file=path.file_name().and_then(|s|s.to_str()).unwrap_or("").to_lowercase();
    let extension=path.extension().and_then(|s|s.to_str()).unwrap_or("");
    for rule in list(db)? {
        if (rule.contains.is_empty()||file.contains(&rule.contains.to_lowercase())) && (rule.extension.is_empty()||extension.eq_ignore_ascii_case(&rule.extension)) {
            category=rule.category;why=format!("Rule: {}",rule.name);break;
        }
    }
    Ok((category,name,why))
}

pub fn reorder(db:&Connection,input:RuleMove)->Result<usize,String>{
    if input.id.len()>64||!matches!(input.direction.as_str(),"up"|"down"){return Err("Invalid rule or direction.".into())}
    let tx=db.unchecked_transaction().map_err(|e|e.to_string())?;
    let all=list(&tx)?;let Some(index)=all.iter().position(|r|r.id==input.id) else{return Err("Rule not found.".into())};
    let other=if input.direction=="up" {index.checked_sub(1)} else if index+1<all.len(){Some(index+1)}else{None};
    let Some(other)=other else {return Ok(0)};
    // Renumber the bounded list atomically. IDs stay attached to the same rules.
    let mut ids:Vec<&str>=all.iter().map(|r|r.id.as_str()).collect();ids.swap(index,other);
    for (i,id) in ids.into_iter().enumerate(){tx.execute("INSERT INTO rule_order(rule_id,priority) VALUES(?1,?2) ON CONFLICT(rule_id) DO UPDATE SET priority=excluded.priority",params![id,i as i64+1]).map_err(|e|e.to_string())?;}
    tx.commit().map_err(|e|e.to_string())?;Ok(1)
}
