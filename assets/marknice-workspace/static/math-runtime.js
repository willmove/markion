/* Markion math runtime: renders TeX placeholders as self-contained MathJax SVG,
   aligned with the MarkNice Obsidian plugin (mathjax-full tex-svg, fontCache 'none').
   The emitted SVG is pure <path>/<rect> vector output with inline sizing, so it
   survives the WeChat editor's paste-time CSS and tag filtering, and contains no
   hidden MathML duplicate. Must execute before static/vendor/tex-svg-full.js so the
   component picks up this configuration. */
window.MathJax = Object.assign({}, window.MathJax, {
  startup: { typeset: false },
  tex: { packages: { '[-]': ['noundefined', 'noerrors', 'require', 'autoload', 'html'] } },
  svg: { fontCache: 'none' },
  options: { enableMenu: false }
});
(() => {
  const MAX_RENDER_TEX_LENGTH = 12000;

  function mathTex(el, displayMode) {
    const fromAttribute = el.getAttribute('data-tex');
    if (fromAttribute) return fromAttribute;
    return (el.textContent || '')
      .replace(displayMode ? /^\\\[/ : /^\\\(/, '')
      .replace(displayMode ? /\\\]$/ : /\\\)$/, '')
      .trim();
  }

  /* WeChat-friendly SVG polish (same as the Obsidian plugin): width/height move
     from attributes into inline style (ex units, scaling with body font size),
     MathJax's inline vertical-align keeps inline formulas on the text baseline,
     and oversized display formulas scroll sideways instead of being squashed. */
  function polishMathSvg(el, displayMode) {
    const svg = el.querySelector('svg');
    if (!svg) return;
    const width = svg.getAttribute('width');
    const height = svg.getAttribute('height');
    if (width) svg.style.width = width;
    if (height) svg.style.height = height;
    svg.removeAttribute('width');
    svg.removeAttribute('height');
    // These rules normally inherit CSS from a MathJax container. The preview
    // and the standalone SVG used for graphical fallbacks have no wrapper.
    for (const line of svg.querySelectorAll('line[data-line]')) {
      line.setAttribute('stroke-width', '60');
      if (line.classList.contains('mjx-dashed')) line.setAttribute('stroke-dasharray', '140 100');
    }
    if (displayMode) svg.style.setProperty('max-width', '300%', 'important');
  }

  function renderElement(el, displayMode) {
    const tex = mathTex(el, displayMode);
    if (!tex || tex.length > MAX_RENDER_TEX_LENGTH) return;
    const open = displayMode ? '\\[' : '\\(';
    const close = displayMode ? '\\]' : '\\)';
    try {
      const node = MathJax.tex2svg(tex, { display: displayMode });
      const svg = node.querySelector('svg');
      if (!svg || svg.querySelector('[data-mml-node="merror"],[data-mjx-error],script,foreignObject,image,a')) {
        throw new Error('Formula could not be typeset');
      }
      el.replaceChildren(svg);
      polishMathSvg(el, displayMode);
    } catch (_) {
      el.textContent = `${open}${tex}${close}`;
    }
  }

  function renderInto(container) {
    if (!window.MathJax || typeof MathJax.tex2svg !== 'function') return;
    container.querySelectorAll('.math-block, .math-inline').forEach(el => {
      if (!el.closest('pre, code')) renderElement(el, el.classList.contains('math-block'));
    });
  }

  window.MarkionMath = Object.freeze({ renderInto, mathTex });
})();
