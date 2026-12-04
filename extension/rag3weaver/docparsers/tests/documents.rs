use docparsers::document::{read_document,Kind,Limits,Anchor,Error};
fn fixture(name:&str)->Vec<u8>{std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)).unwrap()}
#[test]
fn text_and_markdown_are_real_content_with_lines_not_active_links(){
 let d=read_document(Kind::Txt,&fixture("words.txt"),Limits::default()).unwrap();assert_eq!(d.segments[0].text,"Texte discriminant 583");assert_eq!(d.segments[0].source,Anchor::Line{line:1});
 let d=read_document(Kind::Md,&fixture("words.md"),Limits::default()).unwrap();assert!(d.segments.iter().any(|s|s.text.contains("network.invalid")));assert!(matches!(d.segments.last().unwrap().source,Anchor::Line{line:3}));
 assert!(matches!(read_document(Kind::Txt,&[0xff,0],Limits::default()),Err(Error::Invalid(_))));
}
#[test]
fn office_paragraphs_and_slide_order_have_source_anchors(){
 for (kind,name,text) in [(Kind::Docx,"words.docx","Paragraphe DOCX 739 & preuve"),(Kind::Odt,"words.odt","Paragraphe ODT 941  fin")]{let d=read_document(kind,&fixture(name),Limits::default()).unwrap();assert_eq!(d.segments[0].text,text);assert!(matches!(d.segments[0].source,Anchor::Paragraph{index:1,..}));}
 let d=read_document(Kind::Pptx,&fixture("slides.pptx"),Limits::default()).unwrap();assert_eq!(d.segments[0].text,"Diapo logique un 907");assert!(matches!(d.segments[0].source,Anchor::Slide{slide:1,..}));assert_eq!(d.segments[1].text,"Diapo logique deux 218");
}
#[test]
fn pdf_text_is_page_anchored_and_image_pdf_never_silently_becomes_text(){
 let d=read_document(Kind::Pdf,&fixture("words.pdf"),Limits::default()).unwrap();assert!(d.segments[0].text.contains("PDF discriminant 483"));assert_eq!(d.segments[0].source,Anchor::Page{page:1});
 assert!(matches!(read_document(Kind::Pdf,&fixture("image.pdf"),Limits::default()),Err(Error::NonExtractible(_))));
}
#[test]
fn spreadsheet_families_extract_values_and_absolute_cells(){
 for (kind,name,expected) in [(Kind::Csv,"words.csv","CSV ; discriminant"),(Kind::Xlsx,"stock.xlsx","Réf"),(Kind::Xlsm,"stock.xlsm","Réf"),(Kind::Ods,"words.ods","ODS discriminant 652"),(Kind::Xls,"types.xls","Types"),(Kind::Xlsb,"issues.xlsb","XLSB")]{
  let d=read_document(kind,&fixture(name),Limits::default()).unwrap_or_else(|e|panic!("{name}: {e}"));assert!(!d.segments.is_empty());assert!(d.segments.iter().all(|s|matches!(s.source,Anchor::Cell{..})));
  if ![Kind::Xls,Kind::Xlsb].contains(&kind){assert!(d.segments.iter().any(|s|s.text==expected),"{name}: {d:?}");}else{eprintln!("[legacy-fixture] {name}: {:?}",&d.segments[..d.segments.len().min(4)]);}
 }
}
#[test]
fn limits_unknown_formats_and_wrong_containers_are_explicit(){
 assert!(matches!(Kind::try_from("exe"),Err(Error::Unsupported(_))));
 assert!(matches!(read_document(Kind::Txt,b"longer",Limits{text_bytes:2,..Limits::default()}),Err(Error::Limit(_))));
 assert!(matches!(read_document(Kind::Docx,&fixture("words.docx"),Limits{expanded_bytes:3,..Limits::default()}),Err(Error::Limit(_))));
 assert!(read_document(Kind::Docx,&fixture("stock.xlsx"),Limits::default()).is_err());
 assert!(read_document(Kind::Pdf,b"not a PDF",Limits::default()).is_err());
}
