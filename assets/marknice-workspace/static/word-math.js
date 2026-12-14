/* Convert MathJax's presentation MathML, never authored HTML, to Office Math.
   XML comes only from fixed templates. Unsupported layout rejects one formula. */
(() => {
  const xml = value => String(value).replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\ufffe\uffff]/g, '')
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  const paint = document.createElement('canvas').getContext('2d');
  function rgb(css) {
    if (!css || !paint) return '';
    paint.fillStyle = 'transparent';
    paint.fillStyle = css;
    return /^#[0-9a-f]{6}$/i.test(paint.fillStyle) ? paint.fillStyle.slice(1).toUpperCase() : '';
  }
  const field = (name, value) => `<m:${name}>${value}</m:${name}>`;
  const prop = (name, value) => `<m:${name} m:val="${xml(value)}"/>`;
  const elem = (name, properties, body) => field(name,
    (properties ? field(name + 'Pr', properties) : '') + field('e', body));
  // MathJax can wrap a delimiter in an indented mrow. Word reads only
  // the first character of each delimiter attribute.
  const fences = (left, right, body) => elem('d', prop('begChr', left.trim()) + prop('endChr', right.trim()), body);
  const variants = {
    'double-struck': 'double-struck', script: 'script', fraktur: 'fraktur',
    'sans-serif': 'sans-serif', monospace: 'monospace'
  };
  function run(text, style, upright = false) {
    const variant = style.variant || '';
    const script = variants[variant.replace(/^bold-/, '').replace(/-(bold|italic).*$/, '')];
    const bold = variant.includes('bold'), italic = variant.includes('italic');
    let props = script ? prop('scr', script) : '';
    if (bold || italic || script) props += prop('sty', bold ? (italic ? 'bi' : 'b') : italic ? 'i' : 'p');
    else if (upright || variant === 'normal') props += '<m:nor/>';
    const color = style.color ? `<w:color w:val="${style.color}"/>` : '';
    return field('r', (props ? field('rPr', props) : '') +
      `<w:rPr><w:rFonts w:ascii="Cambria Math" w:hAnsi="Cambria Math"/>${color}<w:sz w:val="${style.size}"/></w:rPr><m:t xml:space="preserve">${xml(text)}</m:t>`);
  }

  const below = new Set(['msub','msubsup','munder','munderover']);
  const above = new Set(['msup','msubsup','mover','munderover']);
  const accents = new Map(Object.entries({
    '¯':'\u0305','^':'\u0302','ˆ':'\u0302','~':'\u0303','˜':'\u0303','→':'\u20d7','←':'\u20d6',
    '↔':'\u20e1','˙':'\u0307','¨':'\u0308','ˇ':'\u030c','´':'\u0301','˘':'\u0306','˚':'\u030a',
    '\u20d7':'\u20d7','‾':'\u0305'
  }));
  function scripted(base, low, high, limits, pre = false) {
    if (limits) {
      if (low) base = field('limLow', field('e', base) + field('lim', low));
      if (high) base = field('limUpp', field('e', base) + field('lim', high));
      return base;
    }
    if (pre) return field('sPre', field('sub', low) + field('sup', high) + field('e', base));
    if (!low && !high) return base;
    return field(low && high ? 'sSubSup' : low ? 'sSub' : 'sSup',
      field('e', base) + (low ? field('sub', low) : '') + (high ? field('sup', high) : ''));
  }

  function largeOperator(node, style) {
    const kind = node.localName;
    const base = below.has(kind) || above.has(kind) ? node.firstElementChild : node;
    if (base?.localName !== 'mo' || !/^[∑∏∐∫∬∭∮∯∰⋂⋃⋀⋁⨀⨁⨂⨄⨆]$/.test(base.textContent)) return null;
    const low = below.has(kind) ? emit(node.children[1], style) : '';
    const high = above.has(kind) ? emit(node.lastElementChild, style) : '';
    const under = (kind === 'munder' || kind === 'mover' || kind === 'munderover') &&
      (style.display || base.getAttribute('movablelimits') === 'false');
    const properties = prop('chr', base.textContent) + prop('limLoc', under ? 'undOvr' : 'subSup') +
      (low ? '' : prop('subHide', 1)) + (high ? '' : prop('supHide', 1));
    return '<m:nary>' + field('naryPr', properties) + field('sub', low) + field('sup', high) + '<m:e>';
  }

  function sequence(nodes, style) {
    let body = '', pending = 0;
    for (let i = 0; i < nodes.length; i++) {
      const node = nodes[i];
      const op = largeOperator(node, style);
      if (op) {
        body += op;
        pending++;
        continue;
      }
      // A binomial has separate OPEN and CLOSE wrappers around a barless fraction.
      if (node.getAttribute('data-mjx-texclass') === 'OPEN' && nodes[i+1]?.localName === 'mfrac' &&
          nodes[i+2]?.getAttribute('data-mjx-texclass') === 'CLOSE') {
        body += fences(node.textContent, nodes[i+2].textContent, emit(nodes[i+1], style));
        i += 2;
      } else {
        body += emit(node, style);
      }
      if (node.localName !== 'mspace' && node.textContent.trim()) {
        body += '</m:e></m:nary>'.repeat(pending);
        pending = 0;
      }
    }
    return body + '</m:e></m:nary>'.repeat(pending);
  }

  function matrix(table, style) {
    if (table.hasAttribute('rowlines') || table.hasAttribute('frame')) {
      throw new Error('Matrix rules require graphical layout');
    }
    const rows = Array.from(table.children, row => {
      if (!['mtr','mlabeledtr'].includes(row.localName)) throw new Error('Unexpected row');
      const cells = Array.from(row.children, cell => emit(cell, style));
      if (row.localName === 'mlabeledtr') cells.push(cells.shift());
      return cells;
    });
    const width = Math.max(...rows.map(row => row.length));
    if (!(width > 0 && width <= 63)) throw new Error('Unsupported matrix size');
    const align = (table.getAttribute('columnalign') || 'center').split(/\s+/);
    if (table.getAttribute('displaystyle') === 'true' && (width === 1 || align.join(' ').startsWith('right left'))) {
      const point = '<m:r><m:t>&amp;</m:t></m:r>';
      return field('eqArr', rows.map(row => field('e', row.join(point))).join(''));
    }
    const dividers = (table.getAttribute('columnlines') || '').split(/\s+/);
    const breaks = [];
    for (let i = 1; i < width; i++) {
      const line = dividers[i-1] || dividers.at(-1);
      if (line === 'solid') breaks.push(i);
      else if (line && line !== 'none') throw new Error('Unsupported column line');
    }
    if (!breaks.length) return cells(rows, width, align);
    // Word's multi-argument delimiter stretches a separator to the height
    // of both submatrices while keeping all cells individually editable.
    let start = 0;
    const groups = [...breaks, width].map(end => {
      const part = cells(rows.map(row => row.slice(start,end)), end-start, align.slice(start,end));
      start = end;
      return field('e', part);
    });
    return field('d', field('dPr', prop('begChr','') + prop('sepChr','|') + prop('endChr','')) + groups.join(''));
  }

  function cells(rows, width, align) {
    const columns = Array.from({length: width}, (_, i) => {
      const pos = align[i] || align.at(-1);
      return field('mc', field('mcPr', prop('count', 1) + prop('mcJc', ['left','right'].includes(pos) ? pos : 'center')));
    }).join('');
    const content = rows.map(row => field('mr', Array.from({length: width}, (_, i) => field('e', row[i] || '')).join(''))).join('');
    return field('m', field('mPr', prop('plcHide', 1) + field('mcs', columns)) + content);
  }

  function emit(node, inherited) {
    const type = node.localName;
    let style = inherited;
    if (node.hasAttribute('mathvariant') || node.hasAttribute('mathcolor') || node.hasAttribute('displaystyle')) {
      style = { ...style, variant: node.getAttribute('mathvariant') || style.variant,
        color: rgb(node.getAttribute('mathcolor')) || style.color,
        display: node.hasAttribute('displaystyle') ? node.getAttribute('displaystyle') === 'true' : style.display };
    }
    const children = [...node.children];
    const child = i => emit(children[i], style);
    const all = () => sequence(children, style);
    const op = largeOperator(node, style);
    if (op) return op + '</m:e></m:nary>';
    if (below.has(type) || above.has(type)) {
      const over = type === 'mover', under = type === 'munder';
      const base = child(0), mark = children[1];
      if ((over || under) && mark.localName === 'mo') {
        const symbol = mark.textContent;
        if (symbol === '―' || symbol === '‾' || (under && symbol === '_')) {
          return elem('bar', prop('pos', over ? 'top' : 'bot'), base);
        }
        if (symbol === '⏞' || symbol === '⏟' || (under && ['→','←','↔'].includes(symbol))) {
          return elem('groupChr', prop('chr', symbol) + prop('pos', over ? 'top' : 'bot') +
            prop('vertJc', over ? 'bot' : 'top'), base);
        }
        if (over && accents.has(symbol) && mark.getAttribute('accent') !== 'false') {
          return elem('acc', prop('chr', accents.get(symbol)), base);
        }
      }
      const low = below.has(type) ? child(1) : '';
      const high = above.has(type) ? child(children.length-1) : '';
      return scripted(base, low, high, over || under || type === 'munderover');
    }
    switch (type) {
      case 'math': case 'mtd': case 'mstyle': case 'mpadded': case 'texatom': return all();
      case 'mrow': {
        const first = children[0], last = children.at(-1);
        if (first?.getAttribute('data-mjx-texclass') === 'OPEN' && last?.getAttribute('data-mjx-texclass') === 'CLOSE') {
          return fences(first.textContent, last.textContent, sequence(children.slice(1, -1), style));
        }
        return all();
      }
      case 'mi': case 'mo': case 'mn': case 'mtext': case 'ms': {
        const text = node.textContent.replace(/[\u2061-\u2064]/g, '');
        if (!text) return '';
        return run(text, style, type === 'mtext' || type === 'ms' || (text.length > 1 && /^[A-Za-z ]+$/.test(text)));
      }
      case 'mspace': {
        if (node.hasAttribute('mathbackground') || node.getAttribute('linebreak') === 'newline') throw new Error('Graphical space');
        const width = parseFloat(node.getAttribute('width'));
        return width > 0 ? run(width >= 0.9 ? '\u2003'.repeat(Math.min(16, Math.round(width))) : '\u2009', style) : '';
      }
      case 'mfrac': {
        const barless = /^0(?:[a-z]+)?$/.test(node.getAttribute('linethickness') || '');
        const props = barless ? field('fPr', prop('type', 'noBar')) : '';
        return field('f', props + field('num', child(0)) + field('den', child(1)));
      }
      case 'msqrt': case 'mroot':
        return field('rad', field('radPr', type === 'msqrt' ? prop('degHide', 1) : '') +
          field('deg', type === 'msqrt' ? '' : child(1)) + field('e', type === 'msqrt' ? all() : child(0)));
      case 'mtable': return matrix(node, style);
      case 'mphantom': return elem('phant', prop('show', 0), all());
      case 'menclose': {
        const notation = (node.getAttribute('notation') || '').split(/\s+/);
        if (notation.length === 1 && notation[0] === 'box') return elem('borderBox','',all());
        const strokes = { updiagonalstrike:'strikeBLTR', downdiagonalstrike:'strikeTLBR',
          horizontalstrike:'strikeH', verticalstrike:'strikeV' };
        if (!notation.every(n => Object.hasOwn(strokes, n))) throw new Error('Unsupported enclosure');
        const props = ['hideTop','hideBot','hideLeft','hideRight',...notation.map(n => strokes[n])].map(n => prop(n, 1)).join('');
        return elem('borderBox', props, all());
      }
      case 'mmultiscripts': {
        let base = child(0), pre = false;
        for (let i = 1; i < children.length; i++) {
          if (children[i].localName === 'mprescripts') { pre = true; continue; }
          base = scripted(base, child(i), child(++i), false, pre);
        }
        return base;
      }
      case 'none': return '';
      default: throw new Error('Unsupported math layout');
    }
  }

  function convert(tex, display, metrics) {
    if (!tex || tex.length > 12000) return null;
    try {
      const mml = MathJax.tex2mml(tex, { display });
      const doc = new DOMParser().parseFromString(mml, 'application/xml');
      if (doc.documentElement.localName !== 'math' || doc.querySelector('parsererror,merror')) return null;
      const style = { display, color: rgb(metrics?.color), size: Math.round((metrics?.fontSize || 16) * 1.5) };
      const body = emit(doc.documentElement, style);
      return body ? field('oMath', body) : null;
    } catch (_) {
      return null;
    }
  }
  window.MarkionOfficeMath = Object.freeze({ convert, xml, rgb });
})();
