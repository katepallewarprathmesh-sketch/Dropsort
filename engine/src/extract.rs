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
    let mut cmd=Command::new(program);
    cmd.args(args).stdin(if input.is_some(){Stdio::piped()}else{Stdio::null()})
        .stdout(Stdio::piped()).stderr(Stdio::null()).kill_on_drop(true);
    // Up to four files can be scanned concurrently. Without a per-process
    // limit, Tesseract's OpenMP workers can multiply across those scans and
    // exhaust CPU/thread quotas on small machines and shared CI runners.
    if program=="tesseract" {cmd.env("OMP_THREAD_LIMIT","1");}
    let mut proc=cmd.spawn().map_err(|_|format!("Install {program} and ensure it is available in PATH."))?;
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
    tokio::time::timeout(Duration::from_secs(60),read_inner(path)).await
        .map_err(|_|"Text extraction exceeded the 60 second limit.".to_string())?
}

async fn read_inner(path: &Path) -> Result<Extracted,String> {
    let size=std::fs::metadata(path).map_err(|_|"Could not read this file.")?.len();
    if size>MAX_FILE{return Err("This file exceeds the 20 MB extraction limit.".into())}
    let ext=path.extension().and_then(|x|x.to_str()).unwrap_or("").to_ascii_lowercase();
    let path_str=path.to_str().ok_or("This path cannot be read as text.")?;
    let mut pages_truncated=false;
    let (bytes,method)=match ext.as_str() {
        "txt"|"md"|"csv"|"log"=> {
            let file=tokio::fs::File::open(path).await.map_err(|_|"Could not read this file.")?;
            let mut bytes=Vec::new();file.take((MAX_TEXT+1) as u64).read_to_end(&mut bytes).await.map_err(|_|"Could not read this file.")?;
            if bytes.contains(&0){return Err("Choose a plain-text file.".into())}
            (bytes,"Plain text".to_string())
        },
        "pdf"=> {
            // PDF pages can be a mixture of text and scans. Process each of the
            // first ten pages, OCRing pages with an empty text layer rather than
            // treating text on one page as evidence that all pages have text.
            let info=command("pdfinfo",&[path_str],None,64_000).await?;
            let info=String::from_utf8_lossy(&info);
            let page_count=info.lines().find_map(|line|line.strip_prefix("Pages:").and_then(|n|n.trim().parse::<usize>().ok()))
                .filter(|n|*n>0).ok_or("Could not determine the PDF page count.")?;
            pages_truncated=page_count>10;
            let output=command("pdftotext",&["-f","1","-l","10","-enc","UTF-8",path_str,"-"],None,MAX_TEXT+1).await?;
            let mut pages:Vec<&[u8]>=output.split(|b|*b==0x0c).collect();
            if output.last()==Some(&0x0c){pages.pop();}
            let expected=page_count.min(10);
            if pages.len()!=expected{return Err("PDF text extraction returned an unexpected page count.".into())}
            let mut combined=Vec::new();let mut ocr_pages=0usize;let mut text_pages=0usize;
            for (index,page) in pages.iter().enumerate() {
                let content=if String::from_utf8_lossy(page).trim().is_empty() {
                    let n=(index+1).to_string();
                    let image=command("pdftoppm",&["-f",&n,"-l",&n,"-r","120","-singlefile","-png",path_str],None,MAX_IMAGE).await?;
                    ocr_pages+=1;
                    command("tesseract",&["stdin","stdout","-l","eng"],Some(image),MAX_TEXT+1).await?
                } else {text_pages+=1;page.to_vec()};
                if !combined.is_empty(){combined.extend_from_slice(b"\n\n");}
                combined.extend_from_slice(&content);
                if combined.len()>MAX_TEXT {combined.truncate(MAX_TEXT+1);break}
            }
            let method=if ocr_pages==0 {"PDF text layer, up to 10 pages".to_string()}
                else if text_pages==0 && expected==1 {"OCR of PDF page 1, English".to_string()}
                else {format!("PDF text/OCR, up to 10 pages; {ocr_pages} OCR page(s), English")};
            (combined,method)
        },
        "png"|"jpg"|"jpeg"|"tif"|"tiff"|"bmp"=> {
            (command("tesseract",&[path_str,"stdout","-l","eng"],None,MAX_TEXT+1).await?,"Image OCR, English".to_string())
        },
        _=>return Err("Choose a text file, PDF, PNG, JPEG, TIFF, or BMP.".into()),
    };
    let truncated=bytes.len()>MAX_TEXT||pages_truncated;
    let text=String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_TEXT)]).trim().to_string();
    if text.is_empty(){return Err("No readable text was found in this file.".into())}
    Ok(Extracted{text,method,truncated})
}
