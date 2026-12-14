/* Local Markdown extensions shared by the publishing page and its browser tests. */
(() => {
  function escapeHtml(value) {
    return value.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  function formula(source, display, inProse = false) {
    const tex = escapeHtml(source.trim());
    if (display && inProse) return `<span class="math-block" data-tex="${tex}">\\[${tex}\\]</span>`;
    return display
      ? `<div class="math-block" data-tex="${tex}">\\[${tex}\\]</div>`
      : `<span class="math-inline" data-tex="${tex}">\\(${tex}\\)</span>`;
  }

  marked.setOptions({ breaks: true, gfm: true, punctuationAdjacentBold: true });
  marked.use({
    tokenizer: {
      emStrong(src, maskedSrc, prevChar) {
        if (!this.options.punctuationAdjacentBold || !src.startsWith('**') || src[2] === '*') return false;

        // Marked passes the full inline mask even after consuming earlier tokens.
        // Search its remaining portion so escaped stars, code and links stay opaque.
        const offset = maskedSrc.length - src.length;
        if (maskedSrc[offset - 1] === '*') return false;
        const mask = maskedSrc.slice(offset);
        const close = mask.indexOf('**', 2);
        if (close <= 2 || mask[close + 2] === '*') return false;
        const end = close + 2;
        const word = /^[^\s\p{P}\p{S}]/u;
        const relaxOpen = word.test(prevChar) && /^\*\*[\p{P}\p{S}]/u.test(src);
        const relaxClose = /[\p{P}\p{S}]$/u.test(mask.slice(0, close)) && word.test(src.slice(end));
        if (!relaxOpen && !relaxClose) return false;

        // Present just this candidate at an inline boundary. Marked still handles
        // nested formatting and produces the original strong token and raw text.
        const token = marked.Tokenizer.prototype.emStrong.call(
          this, src.slice(0, end), mask.slice(0, end), relaxOpen ? '' : prevChar
        );
        return token?.type === 'strong' && token.raw.length === end ? token : false;
      }
    },
    renderer: {
      code(token) {
        const language = (token.lang || '').trim().split(/\s+/, 1)[0].toLowerCase();
        if (language === 'math') return formula(token.text, true);
        if (language === 'mermaid') return `<pre data-mn-mermaid><code>${escapeHtml(token.text)}</code></pre>`;
        return false;
      }
    },
    extensions: [{
      name: 'mathBlock', level: 'block',
      start(src) {
        // marked passes the paragraph without its first character. Only a
        // real line break can start a new block inside that paragraph.
        const next = src.search(/\n {0,3}\$\$/);
        return next < 0 ? undefined : next + 1;
      },
      tokenizer(src) {
        const match = /^ {0,3}\$\$((?:\\[\s\S]|[^\\$]|\$(?!\$))+?)\$\$[ \t]*(?:\n|$)/.exec(src);
        if (match) return { type: 'mathBlock', raw: match[0], tex: match[1] };
      },
      renderer: token => formula(token.tex, true)
    }, {
      name: 'mathInline', level: 'inline',
      start: src => src.indexOf('$'),
      tokenizer(src) {
        if (src.startsWith('$$')) {
          const display = /^\$\$((?:\\[\s\S]|[^\\$]|\$(?!\$))+?)\$\$/.exec(src);
          if (display) return { type: 'mathInline', raw: display[0], tex: display[1], display: true };
          return;
        }
        const match = /^\$((?:\\[^\n]|[^\\$\n])+?)\$(?!\d)/.exec(src);
        if (!match || !match[1].trim()) return;
        // Accept symmetric padding ($ x $) but leave currency like $5 and $10 alone.
        if (/^\s/.test(match[1]) !== /\s$/.test(match[1])) return;
        return { type: 'mathInline', raw: match[0], tex: match[1] };
      },
      renderer: token => formula(token.tex, token.display, true)
    }]
  });

  // Decode in image context. Never put Mermaid SVG, interactive handlers or
  // foreign HTML into the article. Preserve the logical size separately.
  async function rasterize(svg, width, height, supersample = 2) {
    if (!(width > 0 && height > 0 && Number.isFinite(width + height))) throw new Error('Invalid size');
    const scale = Math.min(supersample, 4096 / Math.max(width, height), Math.sqrt(8_000_000 / (width * height)));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.ceil(width * scale));
    canvas.height = Math.max(1, Math.ceil(height * scale));
    svg.style.removeProperty('max-width');
    svg.style.removeProperty('width');
    svg.style.removeProperty('height');
    svg.setAttribute('width', canvas.width);
    svg.setAttribute('height', canvas.height);
    const xml = new XMLSerializer().serializeToString(svg);
    const image = new Image();
    image.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(xml);
    await image.decode();
    canvas.getContext('2d').drawImage(image, 0, 0);
    const png = canvas.toDataURL('image/png');
    if (!png.startsWith('data:image/png;base64,')) throw new Error('Could not encode PNG');
    return png;
  }

  const mermaidUrl = new URL('vendor/mermaid.min.js', document.currentScript.src);
  let loading;
  function loadMermaid() {
    if (!loading) loading = new Promise((resolve, reject) => {
      const script = document.createElement('script');
      script.src = mermaidUrl;
      script.onerror = reject;
      script.onload = () => {
        try {
          mermaid.initialize({
            startOnLoad: false, securityLevel: 'strict', suppressErrorRendering: true,
            htmlLabels: false, flowchart: { htmlLabels: false }, maxTextSize: 65536
          });
          resolve();
        } catch (error) { reject(error); }
      };
      document.head.appendChild(script);
    });
    return loading;
  }

  let serial = 0;
  async function diagram(source) {
    if (!source.trim() || source.length > 65536) throw new Error('Invalid diagram size');
    await loadMermaid();
    const scratch = document.createElement('div');
    scratch.style.cssText = 'position:fixed;left:-100000px;top:0;visibility:hidden';
    document.body.appendChild(scratch);
    try {
      const result = await mermaid.render(`mnDiagram${++serial}`, source, scratch);
      const svg = new DOMParser().parseFromString(result.svg, 'image/svg+xml').documentElement;
      if (svg.localName !== 'svg' || svg.querySelector('script, foreignObject, image')) {
        throw new Error('Unsupported diagram output');
      }
      const { width, height } = svg.viewBox.baseVal;
      return { src: await rasterize(svg, width, height), width, height };
    } finally {
      scratch.remove();
    }
  }

  // Reuse work across an immediate export or edits to surrounding prose.
  const cache = new Map();
  async function replaceDiagram(block) {
    const source = block.textContent;
    try {
      if (!cache.has(source)) {
        if (cache.size >= 12) cache.delete(cache.keys().next().value);
        cache.set(source, diagram(source));
      }
      const { src, width, height } = await cache.get(source);
      const figure = document.createElement('figure');
      figure.style.cssText = 'text-align:center;margin:1em 0';
      const image = document.createElement('img');
      image.src = src;
      image.alt = source;
      image.setAttribute('data-mn-diagram', '');
      image.width = Math.ceil(width);
      image.height = Math.ceil(height);
      image.style.cssText = 'max-width:100%;height:auto;background:white';
      figure.append(image);
      block.replaceWith(figure);
    } catch (_) {
      // Keep the escaped, themed code block on every local failure.
      block.removeAttribute('data-mn-mermaid');
    }
  }

  const pending = new WeakMap();
  __mnHooks.afterRender.push(container => {
    const article = container.firstElementChild;
    const blocks = [...container.querySelectorAll('pre[data-mn-mermaid]')];
    if (!article || !blocks.length) return;
    pending.set(article, Promise.all(blocks.map(replaceDiagram)).then(() => {
      if (container.firstElementChild === article) container.dataset.html = container.innerHTML;
    }));
  });

  window.MarkionRendering = Object.freeze({ rasterize, ready: article => pending.get(article) });
})();
