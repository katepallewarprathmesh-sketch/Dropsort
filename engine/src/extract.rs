//! Bounded, user-initiated text extraction via separately installed local tools.
//! External parsers are separate processes, but are not an OS sandbox.
use serde::Serialize;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{io::{AsyncReadExt, AsyncWriteExt}, process::Command};

const MAX_FILE: u64 = 20_000_000;
const MAX_TEXT: usize = 32_000;
const MAX_IMAGE: usize = 12_000_000;

#[derive(Serialize)]
pub struct Extracted { pub text: String, pub method: String, pub truncated: bool }

async fn command(program: &str, args: &[&str], input: Option<Vec<u8>>, limit: usize) -> Result<Vec<u8>,String> {
    let mut proc=Command::new(program).args(args).stdin(if input.is_some(){Stdio::piped()}else{Stdio::null()})
        .stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true).spawn()
        .map_err(|_|format!("Install {program} and ensure it is available in PATH."))?;
    let output=proc.stdout.take().ok_or("Could not read the extraction output.")?;
    if let Some(bytes)=input {
        let mut stdin=proc.stdin.take().ok_or("Could not prepare OCR.")?;
        tokio::spawn(async move {let _=stdin.write_all(&bytes).await;});
    }
    let mut result=Vec::new();
    let finish=async {
        output.take((limit+1) as u64).read_to_end(&mut result).await.map_err(|_|"Could not read the extraction output.".to_string())?;
        if result.len()>limit {proc.kill().await.ok();return Err("Extraction output exceeded the safety limit.".to_string())}
        let status=proc.wait().await.map_err(|_|"Extraction failed.".to_string())?;
        if !status.success(){return Err(format!("{program} could not read this file."))}
        Ok(result)
    };
    tokio::time::timeout(Duration::from_secs(30),finish).await.map_err(|_|format!("{program} took too long to finish."))?
}

pub async fn read(path: &Path) -> Result<Extracted,String> {
    let size=std::fs::metadata(path).map_err(|_|"Could not read this file.")?.len();
    if size>MAX_FILE{return Err("This file exceeds the 20 MB extraction limit.".into())}
    let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    let path_str=path.to_str().ok_or("This path cannot be read as text.")?;
    let (bytes,method)=match ext.as_str() {
        "txt"|"md"|"csv"|"log"=> {
            let file=tokio::fs::File::open(path).await.map_err(|_|"Could not read this file.")?;
            let mut bytes=Vec::new();file.take((MAX_TEXT+1) as u64).read_to_end(&mut bytes).await.map_err(|_|"Could not read this file.")?;
            if bytes.contains(&0){return Err("Choose a plain-text file.".into())}
            (bytes,"Plain text")
        },
        "pdf"=> {
            let output=command("pdftotext",&["-f","1","-l","10","-enc","UTF-8",path_str,"-"],None,MAX_TEXT+1).await?;
            if !String::from_utf8_lossy(&output).trim().is_empty(){(output,"PDF text layer, up to 10 pages")}
            else {
                let image=command("pdftoppm",&["-f","1","-l","1","-r","120","-singlefile","-png",path_str],None,MAX_IMAGE).await?;
                let text=command("tesseract",&["stdin","stdout","-l","eng"],Some(image),MAX_TEXT+1).await?;
                (text,"OCR of PDF page 1, English")
            }
        },
        "png"|"jpg"|"jpeg"|"tif"|"tiff"|"bmp"=> {
            (command("tesseract",&[path_str,"stdout","-l","eng"],None,MAX_TEXT+1).await?,"Image OCR, English")
        },
        _=>return Err("Choose a text file, PDF, PNG, JPEG, TIFF, or BMP.".into()),
    };
    let truncated=bytes.len()>MAX_TEXT;
    let text=String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_TEXT)]).trim().to_string();
    if text.is_empty(){return Err("No readable text was found in this file.".into())}
    Ok(Extracted{text,method:method.into(),truncated})
}
