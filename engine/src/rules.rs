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

pub fn list(db:&Connection)->Result<Vec<Rule>,String>{
    let mut stmt=db.prepare("SELECT id,name,contains,extension,category FROM rules ORDER BY rowid ASC").map_err(|e|e.to_string())?;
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
    db.execute("INSERT INTO rules(id,name,contains,extension,category) VALUES(?1,?2,?3,?4,?5)",params![Uuid::new_v4().to_string(),name,contains,extension,input.category]).map_err(|e|e.to_string())
}
pub fn remove(db:&Connection,id:&str)->Result<usize,String>{
    if id.len()>64{return Err("Invalid rule.".into())}
    db.execute("DELETE FROM rules WHERE id=?1",params![id]).map_err(|e|e.to_string())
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
