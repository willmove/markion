/* Native OOXML for MarkNice articles containing editable equations.
   Consume only the detached, resource-checked Word snapshot. HTML altChunk
   remains the compatibility path for articles without native equations. */
(() => {
  const { xml, rgb } = MarkionOfficeMath;
  const office = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
  const word = 'http://schemas.openxmlformats.org/wordprocessingml/2006/main';
  const math = 'http://schemas.openxmlformats.org/officeDocument/2006/math';
  const drawing = 'http://schemas.openxmlformats.org/drawingml/2006';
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
    const size = clamp(px(css.fontSize, parent.size) || parent.size, 6, 100);
    const code = tag === 'CODE' || tag === 'PRE' || parent.code;
    const border = css.borderLeftStyle === 'solid' ? rgb(css.borderLeftColor) : '';
    return {
      ...parent, size, code,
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
    const font = style.code ? 'Consolas' : 'Calibri';
    const props = `<w:rFonts w:ascii="${font}" w:hAnsi="${font}" w:eastAsia="Microsoft YaHei"/>` +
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
    const heading = /^H[1-6]$/.test(node.tagName);
    const alignment = display ? 'center' : ({center:'center',right:'right',justify:'both'})[style.align] || 'left';
    const border = style.border || (style.quote ? '999999' : '');
    const before = clamp(Math.round(px(node.style.marginTop, style.size) * 15), 0, 1000);
    const after = clamp(Math.round(px(node.style.marginBottom, style.size) * 15), 0, 1000);
    const props = (heading ? '<w:keepNext/>' : '') + (number || '') +
      (border ? wrap('pBdr', `<w:left w:val="single" w:sz="16" w:space="6" w:color="${border}"/>`) : '') +
      shade(style.bg) + `<w:spacing w:before="${before}" w:after="${after}" w:line="276" w:lineRule="auto"/>` +
      (style.quote ? '<w:ind w:left="360"/>' : '') + prop('jc',alignment) +
      (heading ? prop('outlineLvl',Number(node.tagName[1])-1) : '');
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

  function imageRun(id, rid, external, width, height, alt, baseline) {
    const cx = Math.round(width * 9525), cy = Math.round(height * 9525);
    const position = baseline ? wrap('rPr', prop('position',Math.round(baseline * 1.5))) : '';
    const drawingXml = `<wp:inline><wp:extent cx="${cx}" cy="${cy}"/>
      <wp:docPr id="${id}" name="Picture ${id}" descr="${xml(alt)}"/>
      <a:graphic><a:graphicData uri="${drawing}/picture"><pic:pic>
      <pic:nvPicPr><pic:cNvPr id="${id}" name="Picture ${id}"/><pic:cNvPicPr/></pic:nvPicPr>
      <pic:blipFill><a:blip r:${external ? 'link' : 'embed'}="${rid}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>
      <pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="${cx}" cy="${cy}"/></a:xfrm>
      <a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr>
      </pic:pic></a:graphicData></a:graphic></wp:inline>`;
    return wrap('r',position + wrap('drawing',drawingXml));
  }

  async function write({root, equations}, mimeType) {
    const zip = new JSZip();
    const rels = [], lists = [], formats = new Set();
    const drawings = new Map();
    function relationship(type, target, external) {
      const id = `rId${rels.length + 1}`;
      rels.push(rel(id, type, target, external));
      return id;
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
      const factor = Math.min(1, WORD_EXPORT_MAX_IMAGE_WIDTH_PX / width, 800 / height);
      const rid = relationship('image', target, external);
      drawings.set(img,imageRun(id, rid, external, Math.max(1, width*factor), Math.max(1, height*factor),
        img.alt, px(img.style.verticalAlign)));
    }

    function table(node, style) {
      const rows = Array.from(node.rows);
      const count = Math.max(1,...rows.map(row => row.cells.length));
      const width = Math.floor(9072 / count);
      const borders = ['top','left','bottom','right','insideH','insideV'].map(edge =>
        `<w:${edge} w:val="single" w:color="BCC3CC" w:sz="4"/>`).join('');
      const props = wrap('tblPr','<w:tblW w:w="5000" w:type="pct"/>' + wrap('tblBorders',borders));
      const grid = wrap('tblGrid',`<w:gridCol w:w="${width}"/>`.repeat(count));
      const lines = rows.map(row => wrap('tr', Array.from(row.cells, cell => {
        // Fill the entire cell, including space below short labels next to
        // tall fractions and matrices on a dark theme.
        const properties = wrap('tcPr',`<w:tcW w:w="${width}" w:type="dxa"/>` + shade(rgb(cell.style.backgroundColor) || style.bg));
        const contents = blocks(cell, style);
        return wrap('tc',properties + contents + (contents.endsWith('</w:p>') ? '' : '<w:p/>'));
      }).join(''))).join('');
      return wrap('tbl',props+grid+lines);
    }

    // Flush inline runs only at block boundaries. In particular the two sides
    // of an inline equation must remain in the very same paragraph.
    function blocks(node, parent, depth = 0, number = '') {
      const style = styled(node, parent);
      let out = '', inline = '';
      function flush() {
        if (inline) {
          out += paragraph(node, style, inline, number);
          inline = '';
          number = '';
        }
      }
      function visit(child, current) {
        if (child.nodeType === Node.TEXT_NODE) {
          let value = child.nodeValue;
          if (!current.pre) {
            if (/^\s*$/.test(value) && (!inline || value.includes('\n'))) return;
            value = value.replace(/[ \t\r\n]+/g,' ');
          }
          inline += run(value, current);
          return;
        }
        if (child.nodeType !== Node.ELEMENT_NODE || child.style?.display === 'none') return;
        const eq = equations.get(child);
        if (eq) {
          if (eq.display) {
            flush();
            out += paragraph(child,current,`<m:oMathPara>${eq.omml}</m:oMathPara>`,number,true);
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

    const content = blocks(root, { size: 16, color: '333333', align: 'left' });
    if (!content.includes('<m:oMath>')) throw new Error('Missing Office Math');
    const section = '<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1417" w:bottom="1440" w:left="1417" w:header="708" w:footer="708" w:gutter="0"/></w:sectPr>';
    const main = `<w:document xmlns:w="${word}" xmlns:m="${math}" xmlns:r="${office}"
      xmlns:wp="${drawing}/wordprocessingDrawing" xmlns:a="${drawing}/main" xmlns:pic="${drawing}/picture">
      <w:body>${content}${section}</w:body></w:document>`;
    zip.file('word/document.xml', header+main);
    const part = (name, type) => `<Override PartName="/word/${name}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.${type}+xml"/>`;
    let types = part('document','document.main') + part('settings','settings');
    zip.file('word/settings.xml', header+
      `<w:settings xmlns:w="${word}" xmlns:m="${math}"><m:mathPr><m:mathFont m:val="Cambria Math"/><m:defJc m:val="centerGroup"/></m:mathPr></w:settings>`);
    relationship('settings','settings.xml');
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
