/* Native OOXML for every MarkNice article. Consume only the detached,
   resource-checked Word snapshot, preserving equation and image identity. */
(() => {
  const { xml, rgb } = MarkionOfficeMath;
  const office = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
  const word = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main';
  const math = 'http://schemas.openxmlformats.org/officeDocument/2006/math';
  const drawing = 'http://schemas.openxmlformats.org/drawingml/2006';
  const pageWidth = 11906, sideMargin = 1417; // A4, in twips
  const textWidth = pageWidth - 2 * sideMargin;
  const header = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>';
  const wrap = (name, body) => `<w:${name}>${body}</w:${name}>`;
  const prop = (name, val) => `<w:${name} w:val="${xml(val)}"/>`;
  const shade = color => color ? `<w:shd w:val="clear" w:fill="${color}"/>` : '';
  const clamp = (n, lo, hi) => Math.min(hi, Math.max(lo, n));
  const relationships = items => header +
    `<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">${items.join('')}</Relationships>`;
  const rel = (id, type, target, external = false) =>
    `<Relationship Id="${id}" Type="${office}/${type}" Target="${xml(target)}"${external ? ' TargetMode="External"' : ''}/>`;

  function px(value, size = 16) {
    if (!value || !/^-?[\d.]+(?:px|pt|em|rem)?$/.test(value)) return 0;
    return (parseFloat(value) || 0) * (value.endsWith('pt') ? 4/3 : value.endsWith('em') ? size : 1);
  }
  function styled(node, parent) {
    const css = node.style, tag = node.tagName;
    const heading = parent.heading || /^H[1-6]$/.test(tag);
    const size = clamp((parent.layout.FontSize && !heading && !parent.code)
      ? parent.layout.FontSize * 4/3 : px(css.fontSize, parent.size) || parent.size, 6, 100);
    const code = tag === 'CODE' || tag === 'PRE' || parent.code;
    const border = css.borderLeftStyle === 'solid' ? rgb(css.borderLeftColor) : '';
    return {
      ...parent, size, code, heading,
      cell:parent.cell || tag === 'TD' || tag === 'TH',
      color: rgb(css.color) || parent.color,
      bg: rgb(css.backgroundColor) || parent.bg,
      align: css.textAlign || node.getAttribute('align') || parent.align,
      border: border || parent.border,
      bold: parent.bold || /^(B|STRONG|TH|H[1-6])$/.test(tag) || css.fontWeight === 'bold' || parseInt(css.fontWeight) >= 600,
      italic: parent.italic || /^(I|EM)$/.test(tag) || css.fontStyle === 'italic',
      strike: parent.strike || /^(S|DEL|STRIKE)$/.test(tag) || css.textDecorationLine.includes('line-through'),
      underline: parent.underline || tag === 'U' || css.textDecorationLine.includes('underline'),
      script: tag === 'SUP' ? 'superscript' : tag === 'SUB' ? 'subscript' : parent.script,
      pre: parent.pre || tag === 'PRE',
      quote: parent.quote || tag === 'BLOCKQUOTE'
    };
  }

  function run(text, style) {
    if (!text) return '';
    const font = style.code ? 'Consolas' : xml(style.layout.Font || 'Calibri');
    const east = xml(style.layout.Font || 'Microsoft YaHei');
    const props = `<w:rFonts w:ascii="${font}" w:hAnsi="${font}" w:eastAsia="${east}"/>` +
      (style.bold ? '<w:b/>' : '') + (style.italic ? '<w:i/>' : '') + (style.strike ? '<w:strike/>' : '') +
      prop('color',style.color) + prop('sz', Math.round(style.size * 1.5)) +
      (style.underline || style.link ? prop('u','single') : '') + shade(style.bg) +
      (style.script ? prop('vertAlign',style.script) : '');
    const content = xml(text).replace(/\r?\n/g, '</w:t><w:br/><w:t xml:space="preserve">')
      .replace(/\t/g, '</w:t><w:tab/><w:t xml:space="preserve">');
    const item = wrap('r', wrap('rPr', props) + `<w:t xml:space="preserve">${content}</w:t>`);
    return style.link ? `<w:hyperlink r:id="${style.link}">${item}</w:hyperlink>` : item;
  }

  function paragraph(node, style, body, number, display = false) {
    const layout = style.layout;
    const heading = /^H[1-6]$/.test(node.tagName);
    const align = display ? 'center' : ({center:'center',right:'right',justify:'both'})[style.align] || 'left';
    const border = style.cell ? '' : style.border || (style.quote ? '999999' : '');
    const prose = !heading && !display && !style.cell && !style.pre;
    const gap = (value, override) => style.cell || style.alert ? 0 : prose && override != null
      ? override*20 : clamp(Math.round(px(value,style.size)*15),0,1000);
    const before = gap(node.style.marginTop, layout.Before);
    const after = gap(node.style.marginBottom, layout.After);
    const line = style.figure ? 240 : style.cell ? 264 : prose && layout.Line ? Math.round(layout.Line*2.4) : 276;
    const indent = style.quote ? '<w:ind w:left="360"/>' : (layout.Indent && prose && !number &&
      node.tagName === 'P' && !style.figure ? '<w:ind w:firstLineChars="200"/>' : '');
    const props = (heading ? prop('pStyle','Heading'+style.level) + '<w:keepNext/><w:keepLines/>' : '') +
      ((style.figure && layout.Captions) || style.headerCell ? '<w:keepNext/>' : '') +
      (style.newPage ? '<w:pageBreakBefore/>' : '') + '<w:widowControl/>' + (number || '') +
      (border ? wrap('pBdr', `<w:left w:val="single" w:sz="16" w:space="6" w:color="${border}"/>`) : '') +
      shade(style.bg) + (style.tabs || '') +
      `<w:spacing w:before="${before}" w:after="${after}" w:line="${line}" w:lineRule="auto"/>` +
      indent + prop('jc',align) + (heading ? prop('outlineLvl',style.level-1) : '');
    if (heading) body = `<w:bookmarkStart w:id="${style.id}" w:name="_Markion${style.id}"/>${body}<w:bookmarkEnd w:id="${style.id}"/>`;
    return wrap('p',wrap('pPr',props)+body);
  }

  // Real list instances keep nesting, numbering and paragraph editing in Word.
  function listDefinition(id, node, depth) {
    const ordered = node.tagName === 'OL';
    const level = Math.min(depth,8);
    const start = clamp(parseInt(node.getAttribute('start')) || 1, 1, 999999);
    const left = 360 * (level + 1);
    const body = prop('start', start) + prop('numFmt',ordered ? 'decimal' : 'bullet') +
      prop('lvlText',ordered ? `%${level+1}.` : '•') + prop('lvlJc','left') +
      wrap('pPr',`<w:tabs><w:tab w:val="num" w:pos="${left}"/></w:tabs><w:ind w:left="${left}" w:hanging="300"/>`);
    return {
      abstract: `<w:abstractNum w:abstractNumId="${id}"><w:lvl w:ilvl="${level}">${body}</w:lvl></w:abstractNum>`,
      instance: `<w:num w:numId="${id}">${prop('abstractNumId',id)}</w:num>`,
      properties: wrap('numPr', prop('ilvl',level) + prop('numId',id))
    };
  }

  function imageRun(id, rid, external, width, height, alt, baseline, background = false) {
    const cx = Math.round(width * 9525), cy = Math.round(height * 9525);
    const position = baseline ? wrap('rPr', prop('position',Math.round(baseline * 1.5))) : '';
    const start = background ? '<wp:anchor distT="0" distB="0" distL="0" distR="0" simplePos="0" relativeHeight="0" behindDoc="1" locked="1" layoutInCell="1" allowOverlap="1">' +
      '<wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionH>' +
      '<wp:positionV relativeFrom="page"><wp:posOffset>0</wp:posOffset></wp:positionV>' : '<wp:inline>';
    const drawingXml = `${start}<wp:extent cx="${cx}" cy="${cy}"/>${background?'<wp:wrapNone/>':''}
      <wp:docPr id="${id}" name="Picture ${id}" descr="${xml(alt)}"/>
      <a:graphic><a:graphicData uri="${drawing}/picture"><pic:pic>
      <pic:nvPicPr><pic:cNvPr id="${id}" name="Picture ${id}"/><pic:cNvPicPr/></pic:nvPicPr>
      <pic:blipFill><a:blip r:${external ? 'link' : 'embed'}="${rid}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>
      <pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="${cx}" cy="${cy}"/></a:xfrm>
      <a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr>
      </pic:pic></a:graphicData></a:graphic>${background?'</wp:anchor>':'</wp:inline>'}`;
    return wrap('r',position + wrap('drawing',drawingXml));
  }

  function tableCellMargins(cell, layout) {
    // MarkNice themes use the same padding on header and body cells. Use
    // the HTML writer's four compact Word paddings, converted from pt to twips.
    const style = wordCompactTableCellStyle(cell?.getAttribute('style') || '');
    const [top, right, bottom, left] = wordStyleValue(style, 'mso-padding-alt').split(/\s+/);
    function edge(side, value, fallback) {
      const points = parseFloat(value);
      const override = ['top','bottom'].includes(side) ? layout.PadY : layout.PadX;
      const twips = Math.round((override ?? (points > 0 ? points : fallback)) * 20);
      return `<w:${side} w:w="${twips}" w:type="dxa"/>`;
    }
    return wrap('tblCellMar', edge('top',top,1.5) + edge('left',left,7.5) +
      edge('bottom',bottom,1.5) + edge('right',right,7.5));
  }

  // Measure CJK at a full em. A square root allows a verbose column to
  // claim more space without squeezing short labels to one character per line.
  function columnWidths(node, rows, count) {
    const previous = node.previousSibling?.nodeType === Node.TEXT_NODE && !node.previousSibling.textContent.trim()
      ? node.previousSibling.previousSibling : node.previousSibling;
    const comment = previous?.nodeType === Node.COMMENT_NODE && previous.textContent.match(/^\s*markion-cols:\s*([\d,\s]+)$/);
    const authored = comment ? comment[1].split(',').map(Number) : [];
    const weights = authored.length === count && authored.every(n => n>0) && authored.reduce((a,b)=>a+b,0) === 100
      ? authored : Array.from({length:count}, (_,i) => {
        let units = 0;
        for (const row of rows) {
          const text = row.cells[i]?.textContent || '';
          units += Math.min(160, text.length + text.replace(/[\x00-\xff]/g,'').length);
        }
        return Math.sqrt(6 + units/rows.length);
      });
    const sum = weights.reduce((a,b)=>a+b,0);
    let total = 0, prev = 0;
    return weights.map(w => {
      const end = Math.round((total += w)*textWidth/sum);
      const size = end-prev;
      prev = end;
      return size;
    });
  }

  function styles(layout) {
    const font = xml(layout.Font || 'Microsoft YaHei');
    const normal = `<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/>
      <w:rPr><w:rFonts w:ascii="${font}" w:hAnsi="${font}" w:eastAsia="${font}"/>${prop('sz',Math.round(2*(layout.FontSize || 10.5)))}</w:rPr></w:style>`;
    const headings = [1,2,3,4,5,6].map(n=>`<w:style w:type="paragraph" w:styleId="Heading${n}">
      <w:name w:val="heading ${n}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/>
      <w:pPr><w:keepNext/><w:keepLines/>${prop('outlineLvl',n-1)}</w:pPr><w:rPr><w:b/></w:rPr></w:style>`).join('');
    const toc = [1,2,3].map(n=>`<w:style w:type="paragraph" w:styleId="TOC${n}"><w:name w:val="toc ${n}"/>
      <w:basedOn w:val="Normal"/><w:pPr><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="${textWidth-60}"/></w:tabs>
      <w:spacing w:before="0" w:after="60" w:line="260" w:lineRule="auto"/><w:ind w:left="${(n-1)*360}"/></w:pPr>
      <w:rPr>${n===1?'<w:b/>':''}${prop('color','244669')}${prop('sz',n===1?22:20)}</w:rPr></w:style>`).join('');
    return header+`<w:styles xmlns:w="${word}">${normal}${headings}${toc}</w:styles>`;
  }

  function contents(items, label, depth) {
    const entries = items.filter(h=>h.level<=depth);
    if (!entries.length) return '';
    const field = `<w:r><w:fldChar w:fldCharType="begin" w:dirty="true"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \\o "1-${depth}" \\h \\z \\u </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>`;
    return `<w:p><w:pPr><w:keepNext/><w:spacing w:after="240"/></w:pPr><w:r><w:rPr><w:b/><w:color w:val="16365D"/><w:sz w:val="36"/></w:rPr><w:t>${label}</w:t></w:r></w:p>` +
      entries.map((h,i)=>wrap('p',wrap('pPr',prop('pStyle','TOC'+h.level)) + (i===0?field:'') +
        `<w:hyperlink w:anchor="_Markion${h.id}"><w:r><w:t>${xml(h.text)}</w:t></w:r><w:r><w:tab/></w:r><w:fldSimple w:instr=" PAGEREF _Markion${h.id} \\h "><w:r><w:t>–</w:t></w:r></w:fldSimple></w:hyperlink>` +
        (i===entries.length-1?'<w:r><w:fldChar w:fldCharType="end"/></w:r>':''))).join('');
  }

  async function write({root, equations, diagrams, footnotes, snapshot}, mimeType) {
    const layout = snapshot.wordLayout || MarkionWordLayout.snapshot();
    const chinese = /[\u4e00-\u9fff]/.test(snapshot.markdown || '');
    const language = chinese && !/^zh|^ja/.test(snapshot.language) ? 'zh-hans' : snapshot.language;
    const label = key => MarkionWordLayout.label(key,language);
    const headings = [], wide = new Set();
    const first = root.firstElementChild;
    const consume = layout.Cover && first?.tagName === 'H1' && !first.querySelector('img,a') &&
      ![...equations.keys(), ...footnotes.keys()].some(el=>first.contains(el));
    const shift = consume && root.querySelectorAll('h1').length === 1 ? 1 : 0;
    const title = (layout.Cover && layout.Title) || (consume && first.textContent.trim()) || snapshot.title || 'MarkNice';
    const art = await MarkionWordLayout.artwork(layout);
    const quote = layout.Cover && layout.CoverQuote && !art && (consume ? first.nextElementSibling : first);
    const moveQuote = quote?.tagName === 'BLOCKQUOTE' && quote.textContent.length<420 &&
      !/^\s*\[!/.test(quote.textContent) && !quote.querySelector('table,ul,ol,img,pre');
    const baseStyle = { size:16, color:'333333', align:'left', layout };
    let tableNumber = 0, figureNumber = 0, equationNumber = 0;
    const zip = new JSZip();
    const rels = [], lists = [], formats = new Set();
    const drawings = new Map();
    const noteBodies = [];
    const superscript = '<w:rPr><w:vertAlign w:val="superscript"/></w:rPr>';
    function relationship(type, target, external) {
      const id = `rId${rels.length + 1}`;
      rels.push(rel(id, type, target, external));
      return id;
    }

    const part = (name, type) => `<Override PartName="/word/${name}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.${type}+xml"/>`;
    let types = part('document','document.main') + part('settings','settings') + part('styles','styles');
    zip.file('word/styles.xml',styles(layout));
    relationship('styles','styles.xml');
    let references = '';
    function running(name,tag,body) {
      const id = relationship(name,name+'.xml');
      types += part(name,name);
      references += `<w:${name}Reference w:type="default" r:id="${id}"/>`;
      zip.file('word/'+name+'.xml',header+`<w:${tag} xmlns:w="${word}"><w:p>${body}</w:p></w:${tag}>`);
    }
    if (layout.RunningTitle) running('header','hdr',
      '<w:pPr><w:pBdr><w:bottom w:val="single" w:sz="4" w:color="CBD5E1"/></w:pBdr></w:pPr>'+
      run([...title].slice(0,42).join('') + ([...title].length>42?'…':''),{...baseStyle,color:'64748B',size:12}));
    if (layout.PageNumbers) running('footer','ftr',
      '<w:pPr><w:jc w:val="center"/></w:pPr><w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r></w:fldSimple>');

    function section(landscape,front,firstBody) {
      const page = landscape ? 'w:w="16838" w:h="11906" w:orient="landscape"' : 'w:w="11906" w:h="16838"';
      const m = landscape ? 960 : sideMargin;
      return wrap('sectPr', (front?'':references) +
        `<w:pgSz ${page}/><w:pgMar w:top="${m}" w:right="${m}" w:bottom="${m}" w:left="${m}" w:header="540" w:footer="540" w:gutter="0"/>` +
        (firstBody && layout.PageNumbers ? '<w:pgNumType w:start="1"/>' : '') +
        (landscape ? '<w:vAlign w:val="center"/>' : ''));
    }
    function finish(body,properties) {
      if (body.endsWith('</w:p>') && body.lastIndexOf('</w:pPr>')>body.lastIndexOf('<w:p>')) {
        const pos = body.lastIndexOf('</w:pPr>');
        return body.slice(0,pos)+properties+body.slice(pos);
      }
      return body+wrap('p',wrap('pPr','<w:spacing w:before="0" w:after="0" w:line="20" w:lineRule="exact"/>'+properties));
    }

    function cover() {
      let background = '';
      if (art) {
        const target = 'media/cover.'+art.ext;
        formats.add(art.ext);
        zip.file('word/'+target,art.bytes);
        const rid = relationship('image',target);
        background = imageRun(drawings.size+1,rid,false,pageWidth/15,16838/15,'Cover',0,true);
      }
      return [[title,art?44:48,'16365D'],[layout.Subtitle,30,'176CAD'],[layout.Details,21,'425C76']]
        .map(([text,size,color],i) => !text ? '' : wrap('p',
          wrap('pPr',`<w:spacing w:before="${i ? 120 : art?300:1900}" w:after="160" w:line="280" w:lineRule="auto"/>`+
            (art?'<w:ind w:right="2760"/>':'')+prop('jc',art?'left':'center')) + (i?'':background) +
          run(text,{...baseStyle,size:size*2/3,color,bold:i===0}))).join('') + (moveQuote?blocks(quote,baseStyle):'');
    }

    function sequence(key,n) {
      return `<w:fldSimple w:instr=" SEQ ${key} \\* ARABIC "><w:r><w:t>${n}</w:t></w:r></w:fldSimple>`;
    }
    function caption(key) {
      if (!layout.Captions) return '';
      const isTable = key === 'Table';
      return wrap('p', wrap('pPr',(isTable?'<w:keepNext/>':'')+'<w:spacing w:before="80" w:after="120"/>'+prop('jc','center'))+
        run(label(key)+' ',{...baseStyle,size:13,color:'435D7C'})+sequence(key,isTable ? ++tableNumber : ++figureNumber));
    }

    // Dimensions for local images come from their bytes. Remote images stay
    // links and must never cause an export-time fetch.
    for (const img of root.querySelectorAll('img')) {
      const src = img.getAttribute('src') || '';
      const match = /^data:image\/(png|jpeg|gif|webp);base64,/i.exec(src);
      const external = !match;
      if (external && !/^https?:\/\//i.test(src)) continue;
      const id = drawings.size + 1;
      let target = src, width = img.width, height = img.height;
      if (match) {
        const ext = match[1].toLowerCase();
        const dimensions = wordDataImageDimensions(src) || await wordMeasureImage(src, null);
        if (!(width > 0 && height > 0)) {
          width = dimensions?.width;
          height = dimensions?.height;
        }
        target = `media/image${id}.${ext}`;
        formats.add(ext);
        zip.file(`word/${target}`, src.slice(match[0].length), {base64:true});
      }
      if (!(width > 0 && height > 0)) { width = 320; height = 180; }
      const diagram = diagrams.has(img);
      const landscape = diagram && layout.Landscape && img.parentElement.parentElement === root &&
        width >= 500 && width/height >= 1.1 && (height >= 100 || /subgraph/i.test(img.alt));
      if (landscape) {
        wide.add(img.parentElement);
        const heading = img.parentElement.previousElementSibling;
        if (heading && /^H[1-6]$/.test(heading.tagName)) wide.add(heading);
      }
      const available = (layout.Captions ? 535 : 560) - (wide.has(img.parentElement?.previousElementSibling) ? 100 : 0);
      const factor = landscape ? Math.min(990/width, available/height) :
        diagram ? Math.min(textWidth/15/width,800/height) : Math.min(1, WORD_EXPORT_MAX_IMAGE_WIDTH_PX/width,800/height);
      const rid = relationship('image', target, external);
      drawings.set(img,imageRun(id, rid, external, Math.max(1, width*factor), Math.max(1, height*factor),
        img.alt, px(img.style.verticalAlign)));
    }

    function table(node, style) {
      const rows = Array.from(node.rows);
      const count = Math.max(1,...rows.map(row => row.cells.length));
      const widths = columnWidths(node,rows,count);
      const first = rows[0]?.cells[0];
      const color = rgb(first?.style.borderLeftColor) || 'BCC3CC';
      const borders = ['top','left','bottom','right','insideH','insideV'].map(edge =>
        `<w:${edge} w:val="single" w:color="${color}" w:sz="4"/>`).join('');
      // Word compatibility mode adds the cell insets to percentage widths.
      const props = wrap('tblPr',`<w:tblW w:w="${textWidth}" w:type="dxa"/>` + wrap('tblBorders',borders) +
        '<w:tblLayout w:type="fixed"/>' + tableCellMargins(first,layout));
      const grid = wrap('tblGrid',widths.map(width=>`<w:gridCol w:w="${width}"/>`).join(''));
      const lines = rows.map((row,index) => {
        const header = row.parentNode.tagName === 'THEAD' || (index === 0 && !!row.querySelector('th'));
        const rowProps = wrap('trPr','<w:cantSplit/>'+(layout.Repeat && header ? '<w:tblHeader/>':''));
        return wrap('tr',rowProps+Array.from(row.cells,(cell,col) => {
          const own = rgb(cell.style.backgroundColor);
          const bg = header ? (layout.HeaderFill ? own || 'E5EDF9' : style.bg) :
            own || (layout.Banded && index%2===0 && (!style.bg || style.bg==='FFFFFF') ? 'F3F6FA' : style.bg);
          const properties = wrap('tcPr',`<w:tcW w:w="${widths[col]}" w:type="dxa"/>` + shade(bg) + prop('vAlign',header?'center':'top'));
          const contents = blocks(cell, {...style, bg, headerCell:!!header});
          return wrap('tc',properties + contents + (contents.endsWith('</w:p>') ? '' : '<w:p/>'));
        }).join(''));
      }).join('');
      return caption('Table') + wrap('tbl',props+grid+lines);
    }

    // Consume an alert marker only in a quote's first text node. The DOM
    // carrying editable equations stays intact, including for repeated exports.
    const alerts = {
      NOTE:['Note','0969DA','EFF6FF'], TIP:['Tip','1A7F37','ECF9F0'], IMPORTANT:['Important','8250DF','F5F1FD'],
      WARNING:['Warning','9A6700','FFF8E5'], CAUTION:['Caution','C22432','FFF2F2']
    };
    const markers = new Map();
    const sections = [];
    let landscape = false;
    // Flush inline runs only at block boundaries. In particular the two sides
    // of an inline equation must remain in the very same paragraph.
    function blocks(node, parent, depth = 0, number = '') {
      const style = styled(node, parent);
      let out = '', inline = '';
      if (node.tagName === 'BLOCKQUOTE') {
        const marker = node.firstElementChild?.firstChild;
        const match = marker?.nodeType === Node.TEXT_NODE && marker.nodeValue.match(/^\s*\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*/i);
        if (match) {
          const [key,color,fill] = alerts[match[1].toUpperCase()];
          markers.set(marker,{label:label(key),length:match[0].length,color});
          style.border = color;
          style.alert = true;
          style.bg = fill;
        }
      }
      if (style.alert) style.color = '23344B';
      if (style.headerCell && !layout.HeaderFill) {
        style.color = parent.color;
        style.bg = parent.bg;
      }
      if (/^H[1-6]$/.test(node.tagName)) {
        style.id = 1000 + headings.length;
        style.level = Math.max(1, Number(node.tagName[1])-shift);
        style.newPage = layout.Chapter && style.level === 1 && headings.some(h=>h.level===1);
        headings.push({level:style.level,id:style.id,text:node.textContent.trim()});
      }
      style.figure = node.tagName === 'P' && node.children.length === 1 && node.firstElementChild.tagName === 'IMG' && !node.textContent.trim();
      function flush() {
        if (inline) {
          out += paragraph(node, style, inline, number) + (style.figure ? caption('Figure') : '');
          inline = '';
          number = '';
        }
      }
      function visit(child, current) {
        if (child.nodeType === Node.TEXT_NODE) {
          let value = child.nodeValue;
          const marker = markers.get(child);
          if (marker) {
            inline += run(marker.label,{...current,bold:true,color:marker.color});
            value = value.slice(marker.length);
          }
          if (!snapshot.markdown?.includes('\u200e') && /^(TD|TH|LI)$/.test(child.parentNode.tagName) &&
              /^(STRONG|CODE)$/.test(child.nextSibling?.tagName)) value = value.replace(/\u200e$/,'');
          if (!current.pre) {
            if (/^\s*$/.test(value) && (!inline || value.includes('\n'))) return;
            value = value.replace(/[ \t\r\n]+/g,' ');
          }
          inline += run(value, current);
          return;
        }
        if (child.nodeType !== Node.ELEMENT_NODE || child.style?.display === 'none') return;
        if (node === root) {
          if ((consume && child === first) || (moveQuote && child === quote)) return;
          if (wide.has(child) !== landscape) {
            flush();
            if (out) sections.push({body:out,landscape});
            out = '';
            landscape = wide.has(child);
          }
        }
        if (footnotes.has(child)) {
          // Each occurrence needs its own Word ID, even for a repeated label.
          const id = noteBodies.push(footnotes.get(child));
          inline += wrap('r', superscript + '<w:footnoteReference w:id="'+id+'"/>');
          return;
        }
        const eq = equations.get(child);
        if (eq) {
          if (eq.display) {
            flush();
            if (layout.Equations) {
              const tabs = `<w:tabs><w:tab w:val="center" w:pos="${textWidth/2}"/><w:tab w:val="right" w:pos="${textWidth-80}"/></w:tabs>`;
              const content = '<w:r><w:tab/></w:r>'+eq.omml+'<w:r><w:tab/><w:t>(</w:t></w:r>'+
                sequence('Equation',++equationNumber)+'<w:r><w:t>)</w:t></w:r>';
              out += paragraph(child,{...current,tabs,align:'left'},content,number);
            } else out += paragraph(child,current,`<m:oMathPara>${eq.omml}</m:oMathPara>`,number,true);
            number = '';
          } else inline += eq.omml;
          return;
        }
        switch (child.tagName) {
          case 'BR': inline += '<w:r><w:br/></w:r>'; return;
          case 'IMG': inline += drawings.get(child) || run(child.alt, current); return;
          case 'TABLE':
            flush();
            out += table(child, styled(child, current));
            return;
          case 'HR':
            flush();
            out += '<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:color="BBBBBB"/></w:pBdr></w:pPr></w:p>';
            return;
          case 'UL': case 'OL': {
            flush();
            const def = listDefinition(lists.length+1,child,depth);
            lists.push(def);
            const listStyle = styled(child,current);
            for (const item of child.children) out += blocks(item,listStyle,depth+1,def.properties);
            return;
          }
          case 'H1': case 'H2': case 'H3': case 'H4': case 'H5': case 'H6':
          case 'DIV': case 'SECTION': case 'P': case 'PRE': case 'BLOCKQUOTE': case 'FIGURE':
            flush();
            out += blocks(child,current,depth,number);
            number = '';
            return;
          default: {
            const next = styled(child,current);
            if (child.tagName === 'A' && child.hasAttribute('href')) {
              next.link = relationship('hyperlink',child.getAttribute('href'),true);
            }
            child.childNodes.forEach(item => visit(item,next));
          }
        }
      }
      node.childNodes.forEach(child => visit(child,style));
      flush();
      return out;
    }

    const body = blocks(root,baseStyle);
    if (body || (!layout.Cover && !sections.length)) sections.push({body:body || '<w:p/>',landscape});
    let content = '';
    if (layout.Cover) {
      const front = section(false,true,false);
      content = sections.length ? finish(cover(),front) : cover()+front;
    }
    if (layout.Contents) {
      const toc = contents(headings,label('Contents'),layout.Depth);
      if (toc) content += finish(toc,section(false,true,false));
    }
    content += sections.map(({body,landscape},i)=>{
      const properties = section(landscape,false,i===0);
      return i===sections.length-1 ? body+properties : finish(body,properties);
    }).join('');
    const main = `<w:document xmlns:w="${word}" xmlns:m="${math}" xmlns:r="${office}"
      xmlns:wp="${drawing}/wordprocessingDrawing" xmlns:a="${drawing}/main" xmlns:pic="${drawing}/picture">
      <w:body>${content}</w:body></w:document>`;
    zip.file('word/document.xml', header+main);
    zip.file('word/settings.xml', header+
      `<w:settings xmlns:w="${word}" xmlns:m="${math}">${layout.Contents?'<w:updateFields w:val="true"/>':''}<m:mathPr><m:mathFont m:val="Cambria Math"/><m:defJc m:val="centerGroup"/></m:mathPr></w:settings>`);
    relationship('settings','settings.xml');
    if (noteBodies.length) {
      const separator = (id,kind) => '<w:footnote w:type="'+kind+'" w:id="'+id+'">' +
        wrap('p',wrap('r','<w:'+kind+'/>')) + '</w:footnote>';
      const notes = noteBodies.map((text,i) => '<w:footnote w:id="'+(i+1)+'">' +
        wrap('p',wrap('r',superscript+'<w:footnoteRef/>')+run(' '+text,{...baseStyle,size:13})) +
        '</w:footnote>').join('');
      zip.file('word/footnotes.xml',header+'<w:footnotes xmlns:w="'+word+'">' +
        separator(-1,'separator') + separator(0,'continuationSeparator') + notes + '</w:footnotes>');
      types += part('footnotes','footnotes');
      relationship('footnotes','footnotes.xml');
    }
    if (lists.length) {
      const definitions = lists.map(list => list.abstract).join('') + lists.map(list => list.instance).join('');
      zip.file('word/numbering.xml', header + `<w:numbering xmlns:w="${word}">${definitions}</w:numbering>`);
      types += part('numbering','numbering');
      relationship('numbering','numbering.xml');
    }
    for (const ext of formats) types += `<Default Extension="${ext}" ContentType="image/${ext}"/>`;
    zip.file('[Content_Types].xml',header+`<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
      <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
      <Default Extension="xml" ContentType="application/xml"/>${types}</Types>`);
    zip.file('_rels/.rels', relationships([rel('rId1','officeDocument','word/document.xml')]));
    zip.file('word/_rels/document.xml.rels',relationships(rels));
    return zip.generateAsync({type:'blob', mimeType, compression:'DEFLATE'});
  }

  window.MarkionWordDocument = Object.freeze({ write });
})();
