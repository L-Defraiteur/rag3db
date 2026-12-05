"""Deterministic minimal document packages; no office application or provider."""
from pathlib import Path
import zipfile
p=Path(__file__).parent/'fixtures'
def archive(name,items):
 with zipfile.ZipFile(p/name,'w') as z:
  for key,body in items:
   i=zipfile.ZipInfo(key,(2026,12,4,0,0,0));i.compress_type=zipfile.ZIP_STORED
   z.writestr(i,body.encode() if isinstance(body,str) else body)
CT='http://schemas.openxmlformats.org/package/2006/content-types'
REL='http://schemas.openxmlformats.org/package/2006/relationships'
O='http://schemas.openxmlformats.org/officeDocument/2006/relationships'
def types(main,kind,extras=''):
 return f'<Types xmlns="{CT}"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/{main}" ContentType="{kind}"/>{extras}</Types>'
def rels(target,kind='officeDocument'):
 return f'<Relationships xmlns="{REL}"><Relationship Id="rId1" Type="{O}/{kind}" Target="{target}"/></Relationships>'
word='<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Paragraphe DOCX 739 &amp; preuve</w:t></w:r></w:p><w:p><w:r><w:t>Deuxième paragraphe</w:t></w:r></w:p></w:body></w:document>'
archive('words.docx',[('[Content_Types].xml',types('word/document.xml','application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml')),('_rels/.rels',rels('word/document.xml')),('word/document.xml',word)])
OFF='urn:oasis:names:tc:opendocument:xmlns:office:1.0';TEXT='urn:oasis:names:tc:opendocument:xmlns:text:1.0';TABLE='urn:oasis:names:tc:opendocument:xmlns:table:1.0'
for ext,mime,body in [('odt','text', '<office:text><text:p>Paragraphe ODT 941<text:s text:c="2"/>fin</text:p></office:text>'),('ods','spreadsheet','<office:spreadsheet><table:table table:name="Mesures"><table:table-row><table:table-cell office:value-type="string"><text:p>ODS discriminant 652</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="37.5"><text:p>37.5</text:p></table:table-cell></table:table-row></table:table></office:spreadsheet>')]:
 mimetype='application/vnd.oasis.opendocument.'+mime
 content=f'<office:document-content xmlns:office="{OFF}" xmlns:text="{TEXT}" xmlns:table="{TABLE}" office:version="1.2"><office:body>{body}</office:body></office:document-content>'
 manifest=f'<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2"><manifest:file-entry manifest:full-path="/" manifest:media-type="{mimetype}"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>'
 archive('words.'+ext,[('mimetype',mimetype),('META-INF/manifest.xml',manifest),('content.xml',content)])
P='http://schemas.openxmlformats.org/presentationml/2006/main';A='http://schemas.openxmlformats.org/drawingml/2006/main'
presentation=f'<p:presentation xmlns:p="{P}" xmlns:r="{O}"><p:sldIdLst><p:sldId id="256" r:id="rId2"/><p:sldId id="257" r:id="rId1"/></p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>'
def slide(text):return f'<p:sld xmlns:p="{P}" xmlns:a="{A}"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id="2" name="Text"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>'
slide_types=''.join(f'<Override PartName="/ppt/slides/slide{i}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>' for i in [1,2])
slide_rels=f'<Relationships xmlns="{REL}"><Relationship Id="rId1" Type="{O}/slide" Target="slides/slide1.xml"/><Relationship Id="rId2" Type="{O}/slide" Target="slides/slide2.xml"/></Relationships>'
archive('slides.pptx',[('[Content_Types].xml',types('ppt/presentation.xml','application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml',slide_types)),('_rels/.rels',rels('ppt/presentation.xml')),('ppt/presentation.xml',presentation),('ppt/_rels/presentation.xml.rels',slide_rels),('ppt/slides/slide1.xml',slide('Diapo logique deux 218')),('ppt/slides/slide2.xml',slide('Diapo logique un 907'))])
with zipfile.ZipFile(p/'stock.xlsx') as z: items=[(n,z.read(n)) for n in z.namelist()]
archive('stock.xlsm',[(n,b.replace(b'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml',b'application/vnd.ms-excel.sheet.macroEnabled.main+xml')) if n=='[Content_Types].xml' else (n,b) for n,b in items])
def pdf(name,image=False,mixed=False):
 content=b'q 10 0 0 10 20 20 cm /Im0 Do Q' if image else b'BT /F1 14 Tf 50 700 Td (PDF discriminant 483) Tj ET'
 resources=b'<< /XObject << /Im0 6 0 R >> >>' if image else b'<< /Font << /F1 4 0 R >> >>'
 objs=[b'<< /Type /Catalog /Pages 2 0 R >>',b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources '+resources+b' /Contents 5 0 R >>',b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',b'<< /Length '+str(len(content)).encode()+b' >>\nstream\n'+content+b'\nendstream']
 if image or mixed:objs.append(b'<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length 3 >>\nstream\n\xff\0\0\nendstream')
 if mixed:
  objs[1]=b'<< /Type /Pages /Kids [3 0 R 7 0 R] /Count 2 >>'
  image_content=b'q 10 0 0 10 20 20 cm /Im0 Do Q'
  objs.extend([b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im0 6 0 R >> >> /Contents 8 0 R >>',b'<< /Length '+str(len(image_content)).encode()+b' >>\nstream\n'+image_content+b'\nendstream'])
 out=bytearray(b'%PDF-1.4\n');offsets=[0]
 for i,b in enumerate(objs,1):offsets.append(len(out));out+=str(i).encode()+b' 0 obj\n'+b+b'\nendobj\n'
 start=len(out);out+=b'xref\n0 '+str(len(objs)+1).encode()+b'\n0000000000 65535 f \n'
 for off in offsets[1:]:out+=f'{off:010d} 00000 n \n'.encode()
 out+=b'trailer\n<< /Size '+str(len(objs)+1).encode()+b' /Root 1 0 R >>\nstartxref\n'+str(start).encode()+b'\n%%EOF\n';(p/name).write_bytes(out)
pdf('words.pdf');pdf('image.pdf',True);pdf('mixed.pdf',mixed=True)
(p/'words.txt').write_text('Texte discriminant 583\nDeuxième ligne\n',encoding='utf-8');(p/'words.md').write_text('# Titre 671\n\n[Libellé](https://network.invalid/ne-pas-suivre)\n',encoding='utf-8');(p/'words.csv').write_text('libellé;valeur\n"CSV ; discriminant";83\n',encoding='utf-8')

# Adversarial packages for discriminating tests, not claimed as valid documents.
with zipfile.ZipFile(p/'words.docx') as z: word_parts=[(n,z.read(n)) for n in z.namelist()]
archive('spoofed.docx',[(n,b.replace(b'wordprocessingml.document.main+xml',b'spreadsheetml.sheet.main+xml')) if n=='[Content_Types].xml' else (n,b) for n,b in word_parts])
with zipfile.ZipFile(p/'slides.pptx') as z: slide_parts=[(n,z.read(n)) for n in z.namelist()]
archive('aliased-slides.pptx',[(n,b.replace(b'xmlns:r=',b'xmlns:rel=').replace(b'r:id=',b'rel:id=')) if n=='ppt/presentation.xml' else (n,b) for n,b in slide_parts])
with zipfile.ZipFile(p/'stock.xlsx') as z: stock_parts=[(n,z.read(n)) for n in z.namelist()]
archive('hostile-range.xlsx',[(n,b.replace(b'</sheetData>',b'<row r="1048576"><c r="XFD1048576"><v>9</v></c></row></sheetData>')) if n=='xl/worksheets/sheet1.xml' else (n,b) for n,b in stock_parts])

archive('doctype.docx',[(n,b.replace(b'<w:document',b'<!DOCTYPE w:document [<!ENTITY private SYSTEM "file:///not-an-authorized-resource">]><w:document',1)) if n=='word/document.xml' else (n,b) for n,b in word_parts])
