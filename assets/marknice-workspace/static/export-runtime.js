/* Markion export bridge: immutable browser-session artifacts only. */
(() => {
  const MAX_EMBEDDED_IMAGE_BYTES = 8 * 1024 * 1024;
  const MAX_EMBEDDED_IMAGE_TOTAL_BYTES = 24 * 1024 * 1024;
  const MAX_MANAGED_EXPORT_RESOURCES = 64;
  const WORD_IMPORT_MAX_BYTES = 20 * 1024 * 1024;
  const WORD_DOCX_TYPE = 'application/vnd.openxmlformats-officedocument.wordprocessingml.document';
  const PRINT_PAGE_CSS = '@page{margin:15mm 10mm}html,body{margin:0}body{padding:0 20px}img{max-width:100%;height:auto}table,figure,pre,blockquote{break-inside:avoid}';
  const SAFE_DATA_IMAGE = /^data:image\/(?:png|jpeg|gif|webp);base64,[a-z0-9+/=\s]+$/i;
  const BLOCKED_EXPORT_ELEMENTS = 'script,style,link,base,iframe,frame,frameset,object,embed,applet,form,input,button,select,textarea,meta,template';

  function exportedMessage(name, fallback) {
    return typeof locale?.[name] === 'function' || typeof locale?.[name] === 'string'
      ? locale[name]
      : fallback;
  }

  function updateStatus(message) {
    if (statusEl) statusEl.textContent = message;
  }

  function setBusy(button, busy) {
    if (!button) return;
    if ('disabled' in button) button.disabled = busy;
    button.setAttribute('aria-busy', String(busy));
  }

  function appendExportResourceStatus(result) {
    const details = [];
    if (result.fallbackCount) details.push(exportedMessage('exportFallback', n => `${n} images were replaced with text.`)(result.fallbackCount));
    if (result.remoteImageCount) details.push(exportedMessage('exportRemote', n => `${n} remote images remain linked.`)(result.remoteImageCount));
    return details.length ? ` ${details.join(' ')}` : '';
  }

  function escapeHtml(value) {
    const node = document.createElement('span');
    node.textContent = String(value || '');
    return node.innerHTML;
  }

  function launchName() {
    return (document.getElementById('documentName')?.textContent || '').trim();
  }

  function exportTitle(markdown) {
    return extractDocumentTitle(markdown) || launchName() || 'MarkNice export';
  }

  function filenameFor(title, extension) {
    const suffix = String(extension || '').replace(/^\.+/, '').toLowerCase() || 'txt';
    const suffixPattern = new RegExp(`(?:\\.${suffix.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})+$`, 'i');
    let base = String(title || '')
      .replace(/[\\/:*?"<>|]/g, ' ')
      .replace(/[\u0000-\u001f\u007f]/g, ' ')
      .replace(/\s+/g, ' ')
      .trim()
      .replace(suffixPattern, '')
      .replace(/[. ]+$/g, '')
      .trim();
    if (!base) base = 'MarkNice export';
    return `${base.slice(0, 80).replace(/[. ]+$/g, '') || 'MarkNice export'}.${suffix}`;
  }

  // A rule at the top of an article is also valid Markdown. Only consume a
  // closed block whose first significant line introduces a YAML mapping.
  function articleBody(source) {
    const header = /^\uFEFF?---[ \t]*\n([\s\S]*?)\n(?:---|\.\.\.)[ \t]*(?:\n|$)/.exec(source);
    if (!header) return source;
    const first = header[1].split('\n').find(line => !/^\s*(?:#|$)/.test(line));
    return /^\s*(?:[\p{L}\p{N}_-]+|"[^"]+"|'[^']+')\s*:(?:\s|$)/u.test(first || '')
      ? source.slice(header[0].length) : source;
  }

  function parseArticle(markdown, word) {
    // Use Marked's block/inline passes so fences, code spans and escaped
    // brackets remain literal. Keep extensions local to this render.
    const notes = new Map();
    const marker = word ? 'data-mn-note-' + crypto.randomUUID() : null;
    function definition(src) {
      const m = /^ {0,3}\[\^([^\]\n]+)\]:[ \t]*([^\n]*(?:\n(?: {4}|\t)[^\n]*)*)(?:\n|$)/.exec(src);
      if (!m || !m[2].trim() || notes.has(m[1])) return;
      const note = {text:m[2].replace(/\n(?: {4}|\t)/g,'\n').trim(), used:false};
      notes.set(m[1],note);
      return {type:'wordDefinition',raw:m[0],note};
    }
    function reference(src) {
      const m = /^\[\^([^\]\n]+)\](?!\()/.exec(src);
      const note = m && notes.get(m[1]);
      if (!note || this.lexer.state.inRawBlock) return;
      note.used = true;
      return {type:'wordReference',raw:m[0],note};
    }
    const bodies = [];
    const ext = marked.defaults.extensions;
    const html = marked.parse(markdown,{extensions:{
      ...ext, block:[definition,...ext.block], inline:[reference,...ext.inline],
      startBlock:[...ext.startBlock, src => {
        const next = src.search(/\n {0,3}\[\^[^\]\n]+\]:/);
        return next < 0 ? undefined : next + 1;
      }],
      renderers:{
        ...ext.renderers,
        wordDefinition: token => token.note.used ? '' : '<p>'+escapeHtml(token.raw)+'</p>',
        wordReference({note}) {
          if (!note.id) note.id = bodies.push(note.text);
          if (!word) return '<sup>['+note.id+']</sup>';
          return '<sup '+marker+'="'+note.id+'"></sup>';
        }
      }
    }});
    // Marked shares its renderer. Finish the article before parsing note text.
    if (!word) {
      const notesHtml = bodies.map((source, index) =>
        '<p><sup>['+(index+1)+']</sup> '+marked.parseInline(source)+'</p>'
      ).join('');
      return {html:sanitizeForWechat(html + (notesHtml ? '<hr>' + notesHtml : ''))};
    }
    // Keep link targets and local resources out of the footnotes part.
    const text = bodies.map(source => {
      const template = document.createElement('template');
      template.innerHTML = marked.parseInline(source);
      template.content.querySelectorAll('br').forEach(br => br.replaceWith('\n'));
      template.content.querySelectorAll('img').forEach(img => img.replaceWith(img.alt || '🖼'));
      return template.content.textContent || '…';
    });
    return {html:sanitizeForWechat(html),marker,bodies:Object.freeze(text)};
  }

  function renderPreview(source) {
    const markdown = articleBody(source);
    return markdown.includes('[^') ? parseArticle(markdown, false).html : sanitizeForWechat(marked.parse(markdown));
  }

  async function buildExportSnapshot({word = false} = {}) {
    const source = markdownEl.value;
    const markdown = articleBody(source);
    let holder, notes;
    if (word && (markdown !== source || markdown.includes('[^'))) {
      // Measure the Word-only article with the current theme without ever
      // replacing the live preview or changing the Markdown input.
      const {html,marker,bodies} = parseArticle(markdown, true);
      notes = Object.freeze({marker,bodies});
      holder = previewEl.cloneNode(false);
      holder.removeAttribute('id');
      holder.style.cssText = 'position:fixed;visibility:hidden;pointer-events:none;width:'+previewEl.clientWidth+'px';
      holder.innerHTML = html;
      renderMath(holder);
      for (const hook of __mnHooks.afterRender) hook(holder);
      previewEl.after(holder);
    } else {
      window.clearTimeout(window.__markionRenderTimer);
      render();
    }
    // Retain this particular render even if the user edits again while
    // Mermaid is working. Read text, theme and font metrics before awaiting.
    const article = (holder || previewEl).firstElementChild || document.createElement('section');
    try {
      const snapshot = {
        markdown,
        notes,
        title: exportTitle(markdown),
        wordLayout: MarkionWordLayout.snapshot(),
        theme: themeSelect.value,
        fontSizeOffset,
        paraSpacingOffset,
        language: document.documentElement.lang || 'en',
        formulas: [...article.querySelectorAll('.math-inline, .math-block')].map(el => {
          const svg = el.querySelector(':scope > svg');
          if (!svg) return null;
          const { width, height } = svg.getBoundingClientRect();
          const { color, verticalAlign } = getComputedStyle(svg);
          const fontSize = parseFloat(getComputedStyle(el).fontSize);
          return { width, height, color, fontSize, baseline: parseFloat(verticalAlign) || 0 };
        }),
        protectedResources: Object.freeze([...protectedImages.values()]
          .slice(0, MAX_MANAGED_EXPORT_RESOURCES)
          .map(resource => Object.freeze({ id: resource.id, blob: resource.blob || null }))),
      };
      await MarkionRendering.ready(article);
      return Object.freeze({ ...snapshot, articleHtml: article.outerHTML });
    } finally {
      holder?.remove();
    }
  }

  function isLoopbackHost(hostname) {
    const host = String(hostname || '').replace(/^\[|\]$/g, '').toLowerCase();
    return host === 'localhost' || host.endsWith('.localhost') || host === '0.0.0.0' || host === '::1' || /^127\./.test(host);
  }

  function safeHttpUrl(value) {
    try {
      const url = new URL(String(value || ''));
      return (url.protocol === 'https:' || url.protocol === 'http:') && !isLoopbackHost(url.hostname) ? url.href : '';
    } catch (_) {
      return '';
    }
  }

  function resourceForId(snapshot, id) {
    return snapshot.protectedResources.find(resource => resource.id === id) || null;
  }

  function dataUrlForBlob(blob) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onerror = () => reject(reader.error || new Error('could not read managed image'));
      reader.onload = () => resolve(String(reader.result || ''));
      reader.readAsDataURL(blob);
    });
  }

  function replaceWithImageFallback(documentNode, image, index) {
    const fallback = documentNode.createElement('span');
    fallback.setAttribute('style', 'display:block;border:1px dashed #999;padding:8px;color:#666;font-size:12px;');
    const label = (image.getAttribute('alt') || '').replace(/[\u0000-\u001f\u007f]/g, ' ').trim();
    fallback.textContent = label || `Image ${index + 1} unavailable`;
    image.replaceWith(fallback);
  }

  async function prepareExportArticle(snapshot, word = false) {
    const doc = new DOMParser().parseFromString(`<body>${snapshot.articleHtml}</body>`, 'text/html');
    const root = doc.body.firstElementChild || doc.createElement('section');
    root.querySelectorAll(BLOCKED_EXPORT_ELEMENTS).forEach(node => node.remove());
    root.querySelectorAll('svg').forEach(node => {
      if (!node.closest('.math-block, .math-inline')) node.remove();
    });
    if (word) normalizeWordTheme(root, snapshot.theme);
    const footnotes = new Map();
    if (word && snapshot.notes) {
      const {marker,bodies} = snapshot.notes;
      for (const ref of root.querySelectorAll('sup['+marker+']')) {
        const text = bodies[Number(ref.getAttribute(marker))-1];
        if (text) footnotes.set(ref,text);
      }
    }
    const diagrams = word ? new Set(root.querySelectorAll('img[data-mn-diagram]')) : null;
    const equations = word ? await prepareWordGraphics(root, snapshot.formulas, snapshot.wordLayout) : null;
    let fallbackCount = 0;
    let remoteImageCount = 0;
    let embeddedBytes = 0;
    const images = [...root.querySelectorAll('img')];
    for (let index = 0; index < images.length; index += 1) {
      const image = images[index];
      const managed = image.getAttribute('data-mn-local-image-id');
      const original = image.getAttribute('src') || '';
      if (managed) {
        const resource = resourceForId(snapshot, managed);
        if (!resource?.blob || resource.blob.size > MAX_EMBEDDED_IMAGE_BYTES || embeddedBytes + resource.blob.size > MAX_EMBEDDED_IMAGE_TOTAL_BYTES || !/^image\//i.test(resource.blob.type || '')) {
          replaceWithImageFallback(doc, image, index);
          fallbackCount += 1;
          continue;
        }
        try {
          const dataUrl = await dataUrlForBlob(resource.blob);
          if (!SAFE_DATA_IMAGE.test(dataUrl)) throw new Error('unsupported managed image type');
          image.setAttribute('src', dataUrl);
          embeddedBytes += resource.blob.size;
        } catch (_) {
          replaceWithImageFallback(doc, image, index);
          fallbackCount += 1;
        }
        continue;
      }
      if (SAFE_DATA_IMAGE.test(original)) {
        if (image.hasAttribute('data-mn-diagram') || image.hasAttribute('data-mn-formula')) {
          const bytes = Math.ceil((original.length - original.indexOf(',') - 1) * 0.75);
          if (bytes > MAX_EMBEDDED_IMAGE_BYTES || embeddedBytes + bytes > MAX_EMBEDDED_IMAGE_TOTAL_BYTES) {
            replaceWithImageFallback(doc, image, index);
            fallbackCount += 1;
          } else {
            embeddedBytes += bytes;
          }
        }
        continue;
      }
      const remote = safeHttpUrl(original);
      if (remote) {
        image.setAttribute('src', remote);
        remoteImageCount += 1;
        continue;
      }
      replaceWithImageFallback(doc, image, index);
      fallbackCount += 1;
    }
    [root, ...root.querySelectorAll('*')].forEach(node => {
      [...node.attributes].forEach(attribute => {
        const name = attribute.name.toLowerCase();
        if (name.startsWith('on') || name.startsWith('data-') || name === 'id' || name === 'name' || name === 'target' || name === 'formaction') {
          node.removeAttribute(attribute.name);
        } else if (name === 'class') {
          node.removeAttribute(attribute.name);
        } else if (name === 'style' && /(?:url\s*\(|expression\s*\(|behavior\s*:|-moz-binding)/i.test(attribute.value)) {
          node.removeAttribute(attribute.name);
        } else if (name === 'href') {
          const href = safeHttpUrl(attribute.value);
          if (href) node.setAttribute('href', href);
          else node.removeAttribute(attribute.name);
        } else if (name === 'src' && node.tagName !== 'IMG') {
          node.removeAttribute(attribute.name);
        } else if (name === 'srcset') {
          node.removeAttribute(attribute.name);
        }
      });
    });
    const localReference = [...root.querySelectorAll('[src],[href]')].some(node =>
      /(?:blob:|file:|https?:\/\/(?:127\.0\.0\.1|\[::1\]|localhost)(?::\d+)?)/i.test(node.getAttribute('src') || node.getAttribute('href') || '')
    );
    if (localReference || root.querySelector('[data-mn-local-image-id], [data-mn-resource], [data-mn-session]')) {
      throw new Error('unsafe local reference remained in export');
    }
    if (word) prepareWordLayout(root);
    const html = root.outerHTML;
    // Retain the sanitized nodes by identity. No authored attribute, placeholder
    // string or raw HTML can inject XML or refer to another formula.
    const nativeWord = word ? {root, equations, diagrams, footnotes, snapshot} : null;
    return Object.freeze({ articleHtml: html, fallbackCount, remoteImageCount, nativeWord });
  }

  // Restore semantic elements in the detached article. The WeChat preview
  // keeps its ribbons, circle badges and hand-drawn ordered-list markers.
  function normalizeWordTheme(root, theme) {
    const doc = root.ownerDocument;
    for (const ribbon of root.querySelectorAll('section[role="heading"][aria-level]')) {
      const level = ribbon.getAttribute('aria-level');
      const label = ribbon.firstElementChild;
      if (!/^[12]$/.test(level) || label?.tagName !== 'SECTION') continue;
      const h = doc.createElement('h'+level);
      h.style.cssText = ribbon.style.cssText + ';' + label.style.cssText;
      h.append(...label.childNodes);
      ribbon.replaceWith(h);
    }
    if (theme === 'amber' || theme === 'warmred') {
      for (const h of root.querySelectorAll('div > h1, div > h2')) {
        const holder = h.parentElement;
        if (holder.style.textAlign !== 'center' || holder.lastElementChild !== h) continue;
        if (holder.children.length>1 && (theme!=='warmred' || holder.children.length!==2 ||
            !/^\d+$/.test(holder.firstElementChild.textContent))) continue;
        h.style.textAlign = 'center';
        if (theme === 'warmred') {
          h.style.margin = holder.style.margin;
          if (holder.firstElementChild !== h) h.prepend(holder.firstElementChild, '  ');
          else if (h.firstElementChild?.style.verticalAlign === 'middle') h.firstElementChild.after('  ');
        }
        holder.replaceWith(h);
      }
    }
    if (theme === 'amber') {
      for (const ol of root.querySelectorAll('ol')) {
        [...ol.children].forEach((li,i) => {
          const badge = li.firstElementChild;
          if (badge?.tagName === 'SPAN' && badge.textContent === (i+1)+'、' &&
              badge.style.color === 'rgb(200, 114, 42)') badge.remove();
        });
      }
    }
  }

  // Keep short lines left-aligned without splitting paragraphs or
  // cloning the nodes that identify editable equations.
  function prepareWordLayout(root) {
    for (const block of root.querySelectorAll('blockquote, p, li')) {
      // Word stretches short lines ending in a manual break in justified text.
      if (block.style.textAlign === 'justify' && (block.closest('blockquote, li') || block.querySelector('br'))) {
        block.style.textAlign = 'left';
      }
    }
    for (const cell of root.querySelectorAll('th[align], td[align]')) {
      // Markdown alignment takes precedence over a theme's left-aligned header.
      const align = cell.getAttribute('align');
      if (/^(left|center|right)$/.test(align)) cell.style.textAlign = align;
    }
  }

  // Keep the drawing dimensions independent of raster resolution.
  function sizeWordGraphic(image, width, height, baseline = 0) {
    const scale = Math.min(1, WORD_EXPORT_MAX_IMAGE_WIDTH_PX / width, 800 / height);
    image.width = Math.max(1, Math.round(width * scale));
    image.height = Math.max(1, Math.round(height * scale));
    image.style.cssText = `display:inline-block;width:${wordPxToPt(image.width)}pt;height:${wordPxToPt(image.height)}pt;margin:0;vertical-align:${wordPxToPt(baseline * scale)}pt`;
  }

  async function prepareWordGraphics(root, metrics = [], layout = {}) {
    const equations = new Map();
    for (const image of root.querySelectorAll('img[data-mn-diagram]')) {
      sizeWordGraphic(image, image.width, image.height);
      image.style.backgroundColor = 'white';
      // Word ignores HTML5 figure alignment when importing the HTML part.
      if (image.parentElement.tagName === 'FIGURE') {
        const paragraph = root.ownerDocument.createElement('p');
        paragraph.style.cssText = 'text-align:center;margin:10pt 0;page-break-inside:avoid';
        image.parentElement.replaceWith(paragraph);
        paragraph.append(image);
      }
    }
    const formulas = [...root.querySelectorAll('.math-inline, .math-block')];
    for (const [index, el] of formulas.entries()) {
      const svg = el.querySelector(':scope > svg');
      const display = el.classList.contains('math-block');
      const tex = MarkionMath.mathTex(el, display);
      if (display) el.style.cssText = 'text-align:center;margin:10pt 0;page-break-inside:avoid';
      const style = layout.FontSize && !el.closest('h1,h2,h3,h4,h5,h6') ?
        {...metrics[index],fontSize:layout.FontSize*4/3} : metrics[index];
      const omml = MarkionOfficeMath.convert(tex, display, style);
      if (omml) {
        equations.set(el, { display, omml });
        el.textContent = tex;
        continue;
      }
      if (!svg) continue;
      try {
        const { width, height, color, baseline } = metrics[index];
        svg.style.color = color;
        const image = root.ownerDocument.createElement('img');
        image.src = await MarkionRendering.rasterize(svg, width, height, 4);
        image.alt = tex;
        image.setAttribute('data-mn-formula', '');
        sizeWordGraphic(image, width, height, display ? 0 : baseline);
        el.replaceChildren(image);
      } catch (_) {
        el.textContent = tex;
      }
    }
    return equations;
  }

  function prepareWordArticle(snapshot) {
    return prepareExportArticle(snapshot, true);
  }

  function standaloneHtml(snapshot, prepared) {
    const title = escapeHtml(snapshot.title);
    return `<!doctype html>
<html lang="${escapeHtml(snapshot.language)}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; img-src data: http: https:; base-uri 'none'; form-action 'none'; frame-src 'none'; object-src 'none'">
<title>${title}</title>
</head>
<body>
${prepared.articleHtml}
</body>
</html>`;
  }

  function wordHtml(snapshot, bodyHtml) {
    return `<!doctype html>
<html xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:w="urn:schemas-microsoft-com:office:word" xmlns="http://www.w3.org/TR/REC-html40">
<head><meta charset="utf-8"><title>${escapeHtml(snapshot.title)}</title>
<style>
body{font-family:'PingFang SC','Microsoft YaHei',SimHei,sans-serif;font-size:14px;line-height:1.8;color:#333}h1{font-size:24px;margin:20px 0 10px;font-weight:bold}h2{font-size:20px;margin:18px 0 8px;font-weight:bold}h3{font-size:17px;margin:14px 0 6px;font-weight:bold}h4{font-size:15px;margin:12px 0 6px;font-weight:bold}h5{font-size:14px;margin:10px 0 6px;font-weight:bold}h6{font-size:13px;margin:10px 0 6px;font-weight:bold}p{margin:8px 0}ul,ol{margin:10px 0;padding-left:24px}li{margin:6px 0;text-align:left;text-align-last:left;text-justify:none}blockquote{margin:10px 0;padding:8px 16px;border-left:4px solid #ddd;background:#f8f8f8;color:#666}table{border-collapse:collapse;border-spacing:0;width:100%;margin:10px 0;mso-table-lspace:0pt;mso-table-rspace:0pt}td,th{border:1px solid #ccc;padding:2px 10px;mso-padding-alt:1.5pt 7.5pt 1.5pt 7.5pt;line-height:1.25;mso-line-height-rule:at-least}th{background:#f5f5f5;font-weight:bold}pre{background:#f6f6f6;padding:12px;white-space:pre-wrap}code{font-family:Consolas,Monaco,'Courier New',monospace;font-size:13px}img{max-width:560px;display:block;margin:10px auto}figure{text-align:center;margin:14px 0;page-break-inside:avoid}a{color:#0066cc;text-decoration:underline}
</style></head><body>${bodyHtml}</body></html>`;
  }

  async function createDocxBlob(snapshot, prepared) {
    const data = prepared.nativeWord || (await prepareWordArticle(snapshot)).nativeWord;
    return MarkionWordDocument.write(data, WORD_DOCX_TYPE);
  }

  function startDownload(blob, filename) {
    if (!(blob instanceof Blob) || blob.size === 0) throw new Error('empty export blob');
    const objectUrl = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = objectUrl;
    anchor.download = filename;
    anchor.style.display = 'none';
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    window.setTimeout(() => URL.revokeObjectURL(objectUrl), 1_000);
  }

  function hasRenderableContent(snapshot) {
    return !!snapshot.markdown.trim();
  }

  function legacyCopyMarkdown(source) {
    const previousFocus = document.activeElement;
    const selectionStart = markdownEl.selectionStart;
    const selectionEnd = markdownEl.selectionEnd;
    const helper = document.createElement('textarea');
    helper.value = source;
    helper.setAttribute('readonly', '');
    helper.style.cssText = 'position:fixed;left:-99999px;top:0;width:1px;height:1px;opacity:0;';
    document.body.appendChild(helper);
    try {
      helper.select();
      if (!document.execCommand('copy')) throw new Error('clipboard denied');
    } finally {
      helper.remove();
      if (previousFocus?.focus) previousFocus.focus();
      markdownEl.setSelectionRange(selectionStart, selectionEnd);
    }
  }

  async function copyMarkdown() {
    const source = markdownEl.value;
    if (!source.length) {
      updateStatus(exportedMessage('empty', 'Enter content before copying.'));
      return false;
    }
    try {
      try {
        if (!navigator.clipboard?.writeText) throw new Error('modern clipboard unavailable');
        await navigator.clipboard.writeText(source);
      } catch (_) {
        legacyCopyMarkdown(source);
      }
      updateStatus(exportedMessage('markdownCopied', 'Copied Markdown source.'));
      return true;
    } catch (error) {
      console.error(error);
      updateStatus(exportedMessage('markdownDenied', 'Markdown could not be copied.'));
      return false;
    }
  }

  async function downloadHtml() {
    const button = document.getElementById('downloadHtmlBtn');
    if (button?.disabled) return false;
    setBusy(button, true);
    try {
      const snapshot = await buildExportSnapshot();
      if (!hasRenderableContent(snapshot)) {
        updateStatus(exportedMessage('empty', 'Enter content before exporting.'));
        return false;
      }
      updateStatus(exportedMessage('htmlPreparing', 'Preparing themed HTML…'));
      const prepared = await prepareExportArticle(snapshot);
      startDownload(new Blob([standaloneHtml(snapshot, prepared)], { type: 'text/html;charset=utf-8' }), filenameFor(snapshot.title, 'html'));
      updateStatus(`${exportedMessage('htmlDownloaded', 'Themed HTML download started.')}${appendExportResourceStatus(prepared)}`);
      return true;
    } catch (error) {
      console.error(error);
      updateStatus(exportedMessage('exportFailed', 'Export could not be completed.'));
      return false;
    } finally {
      setBusy(button, false);
    }
  }

  async function downloadDocx() {
    const button = document.getElementById('downloadDocxBtn');
    if (button?.disabled) return false;
    setBusy(button, true);
    try {
      const snapshot = await buildExportSnapshot({word:true});
      if (!hasRenderableContent(snapshot)) {
        updateStatus(exportedMessage('empty', 'Enter content before exporting.'));
        return false;
      }
      updateStatus(exportedMessage('docxPreparing', 'Preparing browser-generated DOCX…'));
      const prepared = await prepareWordArticle(snapshot);
      startDownload(await createDocxBlob(snapshot, prepared), filenameFor(snapshot.title, 'docx'));
      updateStatus(`${exportedMessage('docxDownloaded', 'Browser-generated DOCX download started.')}${appendExportResourceStatus(prepared)} ${exportedMessage('docxNote', '')}`.trim());
      return true;
    } catch (error) {
      console.error(error);
      updateStatus(error.message === MarkionWordLayout.label('Error') ? error.message :
        exportedMessage('exportFailed', 'Export could not be completed.'));
      return false;
    } finally {
      setBusy(button, false);
    }
  }

  function isSupportedWordFile(file) {
    if (!file) return false;
    const name = String(file.name || '').toLowerCase();
    return name.endsWith('.docx') || String(file.type || '').toLowerCase() === WORD_DOCX_TYPE;
  }

  async function importWordFile(file) {
    const previous = markdownEl.value;
    const label = document.getElementById('importWordLabel');
    if (label?.getAttribute('aria-busy') === 'true') return false;
    setBusy(label, true);
    try {
      if (!isSupportedWordFile(file)) {
        updateStatus(exportedMessage('importWordInvalid', 'Import failed. Choose a .docx file.'));
        return false;
      }
      if ((file.size || 0) > WORD_IMPORT_MAX_BYTES) {
        updateStatus(exportedMessage('importWordTooLarge', 'The Word file is too large for this workspace (20 MB limit).'));
        return false;
      }
      const runtime = window.MarkionWordImportRuntime;
      if (typeof JSZip === 'undefined' || typeof runtime?.parseDocx !== 'function' || typeof runtime?.htmlToMarkdown !== 'function') {
        throw new Error('Word import runtime unavailable');
      }
      updateStatus(exportedMessage('importWordPreparing', 'Importing Word document…'));
      const html = await runtime.parseDocx(await file.arrayBuffer());
      const markdown = runtime.htmlToMarkdown(html);
      if (!String(markdown || '').trim()) throw new Error('empty conversion');
      markdownEl.value = markdown;
      render();
      updateStatus(exportedMessage(
        'importWordSuccess',
        'Imported into this browser tab only. Copy Markdown or save the session Markdown to keep it in Markion.'
      ));
      return true;
    } catch (error) {
      console.error(error);
      markdownEl.value = previous;
      render();
      updateStatus(exportedMessage('importWordInvalid', 'Import failed. Choose a .docx file.'));
      return false;
    } finally {
      setBusy(label, false);
      const input = document.getElementById('wordFileInput');
      if (input) input.value = '';
    }
  }

  function buildPrintHtml(snapshot, prepared) {
    return `<!doctype html>
<html lang="${escapeHtml(snapshot.language)}">
<head>
<meta charset="utf-8">
<title>${escapeHtml(snapshot.title)}</title>
<style>${PRINT_PAGE_CSS}</style>
</head>
<body>
${prepared.articleHtml}
</body>
</html>`;
  }

  function openHiddenPrintDialog(html, title) {
    const iframe = document.createElement('iframe');
    iframe.setAttribute('title', title);
    iframe.setAttribute('aria-hidden', 'true');
    iframe.style.cssText = 'position:fixed;left:-9999px;top:0;width:800px;height:600px;border:none;';
    document.body.appendChild(iframe);
    const doc = iframe.contentDocument || iframe.contentWindow.document;
    doc.open();
    doc.write(html);
    doc.close();
    doc.title = title;
    const win = iframe.contentWindow;
    const cleanup = () => { if (iframe.parentNode) iframe.remove(); };
    if (win) win.onafterprint = cleanup;
    window.setTimeout(() => {
      win?.print();
      window.setTimeout(cleanup, 60_000);
    }, 300);
  }

  async function savePdf(options = {}) {
    const button = document.getElementById('savePdfBtn');
    if (button?.disabled) return false;
    setBusy(button, true);
    try {
      const snapshot = await buildExportSnapshot();
      if (!hasRenderableContent(snapshot)) {
        updateStatus(exportedMessage('empty', 'Enter content before exporting.'));
        return false;
      }
      updateStatus(exportedMessage('pdfPreparing', 'Preparing themed preview for print…'));
      const prepared = await prepareExportArticle(snapshot);
      const html = buildPrintHtml(snapshot, prepared);
      if (typeof options.capturePrintHtml === 'function') {
        options.capturePrintHtml(html);
      } else {
        openHiddenPrintDialog(html, snapshot.title);
      }
      updateStatus(`${exportedMessage('pdfPrintOpened', 'Choose “Save as PDF” in the print dialog. This prints the MarkNice preview, not Markion’s native PDF export.')}${appendExportResourceStatus(prepared)}`);
      return true;
    } catch (error) {
      console.error(error);
      updateStatus(exportedMessage('exportFailed', 'Export could not be completed.'));
      return false;
    } finally {
      setBusy(button, false);
    }
  }

  window.MarkionWorkspaceExports = Object.freeze({
    renderPreview,
    buildExportSnapshot,
    filenameFor,
    prepareExportArticle,
    prepareWordArticle,
    standaloneHtml,
    wordHtml,
    createDocxBlob,
    copyMarkdown,
    downloadHtml,
    downloadDocx,
    importWordFile,
    buildPrintHtml,
    savePdf,
    MAX_EMBEDDED_IMAGE_BYTES,
    MAX_EMBEDDED_IMAGE_TOTAL_BYTES,
    MAX_MANAGED_EXPORT_RESOURCES,
    WORD_IMPORT_MAX_BYTES,
  });

  document.addEventListener('DOMContentLoaded', () => {
    document.getElementById('copyMarkdownBtn')?.addEventListener('click', copyMarkdown);
    document.getElementById('downloadHtmlBtn')?.addEventListener('click', downloadHtml);
    document.getElementById('downloadDocxBtn')?.addEventListener('click', downloadDocx);
    document.getElementById('savePdfBtn')?.addEventListener('click', () => savePdf());
    document.getElementById('wordFileInput')?.addEventListener('change', event => {
      const file = event.target.files && event.target.files[0];
      if (file) importWordFile(file);
    });
  });
})();
