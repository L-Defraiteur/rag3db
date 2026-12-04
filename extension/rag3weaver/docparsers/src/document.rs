//! Content extraction from caller-authorized bytes. No network, macros or link execution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Txt, Md, Csv, Pdf, Docx, Odt, Pptx, Xlsx, Xlsm, Xls, Xlsb, Ods }
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Unsupported(&'static str), Invalid(String), Limit(&'static str), NonExtractible(&'static str) }
impl std::fmt::Display for Error {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for Error {}
impl TryFrom<&str> for Kind {
    type Error=Error;
    fn try_from(s:&str)->Result<Self,Error>{Ok(match s.trim_start_matches('.').to_ascii_lowercase().as_str(){
        "txt"=>Self::Txt,"md"=>Self::Md,"csv"=>Self::Csv,"pdf"=>Self::Pdf,"docx"=>Self::Docx,"odt"=>Self::Odt,"pptx"=>Self::Pptx,
        "xlsx"=>Self::Xlsx,"xlsm"=>Self::Xlsm,"xls"=>Self::Xls,"xlsb"=>Self::Xlsb,"ods"=>Self::Ods,_=>return Err(Error::Unsupported("format"))})}
}
#[derive(Clone, Copy, Debug)]
pub struct Limits { pub input_bytes:usize,pub expanded_bytes:usize,pub archive_entries:usize,pub segments:usize,pub text_bytes:usize,pub pages:usize }
impl Default for Limits {fn default()->Self{Self{input_bytes:8*1024*1024,expanded_bytes:32*1024*1024,archive_entries:256,segments:100_000,text_bytes:4*1024*1024,pages:512}}}
#[derive(Debug, PartialEq, Eq)]
pub enum Anchor {
    Line{line:usize}, Cell{sheet:String,row:u32,col:u32}, Paragraph{part:String,index:usize},
    Slide{slide:usize,part:String,paragraph:usize}, Page{page:u32},
}
#[derive(Debug, PartialEq, Eq)]
pub struct Segment {pub text:String,pub source:Anchor}
#[derive(Debug)]
pub struct Document {pub segments:Vec<Segment>}
/// Stub before the first missing-family witness. No product-tool accessibility claimed.
pub fn read_document(_kind:Kind,_bytes:&[u8],_limits:Limits)->Result<Document,Error>{Err(Error::Unsupported("content reader not implemented"))}
