/* Word-only preferences live in this tab. Neither cover bytes nor paths are
   posted to the workspace server, saved in browser storage or put in HTML. */
(() => {
  const labels = {
    Typography: ["Body text","正文排版","內文排版","本文","Corps","Text","Texto","본문"],
    Font: ["Body font","正文字体","內文字型","本文のフォント","Police","Schrift","Fuente","글꼴"],
    FontSize: ["Font size","字号","字級","文字サイズ","Taille","Schriftgröße","Tamaño","크기"],
    Line: ["Line spacing","行距","行距","行間","Interligne","Zeilenabstand","Interlineado","줄 간격"],
    Before: ["Space before","段前间距","段前間距","段落前","Avant","Abstand davor","Antes","단락 앞"],
    After: ["Space after","段后间距","段後間距","段落後","Après","Abstand danach","Después","단락 뒤"],
    Indent: ["Indent first line","首行缩进两字符","首行縮排兩字元","字下げ","Retrait initial","Erstzeileneinzug","Sangría inicial","첫 줄 들여쓰기"],
    Cover: ["Separate cover","独立封面","獨立封面","表紙","Couverture","Deckblatt","Portada","표지"],
    Template: ["Cover artwork (DOCX, PNG, JPG)","封面背景（DOCX、PNG、JPG）","封面背景（DOCX、PNG、JPG）","表紙の背景","Fond de couverture","Titelbild","Fondo de portada","표지 배경"],
    Auto: ["Automatic","自动","自動","自動","Auto","Automatisch","Automático","자동"],
    Title: ["Cover title","封面标题","封面標題","タイトル","Titre","Titel","Título","제목"],
    Subtitle: ["Subtitle","副标题","副標題","副題","Sous-titre","Untertitel","Subtítulo","부제"],
    Details: ["Author, version or date","作者、版本或日期","作者、版本或日期","著者・版・日付","Auteur, version ou date","Autor, Version oder Datum","Autor, versión o fecha","저자, 버전, 날짜"],
    CoverQuote: ["Move opening quote onto plain cover","纯色封面使用开篇引用","純色封面使用開頭引文","表紙に引用","Citation sur couverture simple","Zitat auf Deckblatt","Cita en portada simple","표지에 첫 인용"],
    Navigation: ["Pages and navigation","页面与导航","頁面與導覽","ページと目次","Pages et navigation","Seiten und Navigation","Páginas y navegación","페이지 및 탐색"],
    Contents: ["Contents","目录","目錄","目次","Sommaire","Inhaltsverzeichnis","Índice","목차"],
    Depth: ["Contents levels","目录层级","目錄層級","目次の深さ","Niveaux","Ebenen","Niveles","목차 수준"],
    PageNumbers: ["Page numbers","页脚页码","頁尾頁碼","ページ番号","Pagination","Seitenzahlen","Numeración","쪽 번호"],
    RunningTitle: ["Document title in header","页眉显示文档标题","頁首顯示文件標題","ヘッダーに表題","Titre en en-tête","Titel in Kopfzeile","Título en encabezado","머리글 제목"],
    Chapter: ["Start chapters on new pages","一级章节另起一页","章節另起新頁","章ごとに改ページ","Nouvelle page par chapitre","Kapitel auf neuer Seite","Capítulos en página nueva","장마다 새 페이지"],
    Landscape: ["Landscape pages for large diagrams","大型图表自动横向分页","大型圖表自動橫向分頁","大きい図を横向き","Grands schémas en paysage","Große Grafiken quer","Diagramas grandes en horizontal","큰 도표 가로 방향"],
    Captions: ["Number figures and tables","图表题注与编号","圖表標號","図表番号","Légendes numérotées","Abbildungen und Tabellen nummerieren","Numerar figuras y tablas","그림과 표 번호"],
    Equations: ["Number display equations","独立公式编号","獨立公式編號","数式番号","Numéroter les équations","Formelnummern","Numerar ecuaciones","수식 번호"],
    Tables: ["Tables","表格","表格","表","Tableaux","Tabellen","Tablas","표"],
    HeaderFill: ["Highlight header row","突出表头","強調表頭","見出し色","En-tête coloré","Kopfzeile hervorheben","Resaltar encabezado","머리글 강조"],
    Repeat: ["Repeat header on new pages","跨页重复表头","跨頁重複表頭","見出しを繰り返す","Répéter l’en-tête","Kopfzeile wiederholen","Repetir encabezado","머리글 반복"],
    Banded: ["Alternate row colors","隔行底色","隔列底色","交互の行色","Lignes alternées","Zeilen abwechselnd färben","Filas alternas","교차 행 색"],
    PadX: ["Left and right padding","单元格左右边距","儲存格左右邊距","左右の余白","Marges latérales","Rand links und rechts","Margen horizontal","좌우 여백"],
    PadY: ["Top and bottom padding","单元格上下边距","儲存格上下邊距","上下の余白","Marges verticales","Rand oben und unten","Margen vertical","상하 여백"],
    Layout: ["Word layout","Word 排版","Word 排版","Word レイアウト","Mise en page Word","Word-Layout","Diseño de Word","Word 레이아웃"],
    Error: ["Select a PNG, JPEG or DOCX containing a full-page cover image.","请选择 PNG、JPEG 或包含整页封面图的 DOCX。","請選擇 PNG、JPEG 或包含整頁封面圖的 DOCX。","表紙画像が必要です","Image de couverture requise","Titelbild fehlt","Se requiere una imagen de portada","표지 이미지가 필요합니다"],
    Note: ["Note","说明","說明","注記","Note","Hinweis","Nota","참고"],
    Warning: ["Warning","警示","警示","警告","Avertissement","Warnung","Aviso","경고"],
    Tip: ["Tip","提示","提示","ヒント","Conseil","Tipp","Consejo","팁"],
    Important: ["Important","重要","重要","重要","Important","Wichtig","Importante","중요"],
    Caution: ["Caution","风险","風險","注意","Attention","Vorsicht","Precaución","주의"],
    Figure: ["Figure","图","圖","図","Figure","Abbildung","Figura","그림"],
    Table: ["Table","表","表","表","Tableau","Tabelle","Tabla","표"],
    Done: ["Done","完成","完成","完了","Terminé","Fertig","Listo","완료"],
    Reset: ["Reset","恢复默认","重設","リセット","Réinitialiser","Zurücksetzen","Restablecer","초기화"],
    Clear: ["Clear","清除","清除","クリア","Effacer","Entfernen","Quitar","지우기"]
  };
  function label(key, language = document.documentElement.lang) {
    const index = ['en','zh-hans','zh-hant','ja','fr','de','es','ko'].indexOf(language.toLowerCase().replace('zh-cn','zh-hans'));
    return labels[key][Math.max(0,index)];
  }
  const defaults = { Landscape:true, Repeat:true, HeaderFill:true, Banded:true, Depth:2 };
  const button = document.getElementById('wordLayoutBtn');
  let form;
  function snapshot() {
    const values = {...defaults};
    for (const field of form?.querySelectorAll('input') || []) {
      if (field.type === 'checkbox') values[field.name] = field.checked;
      else if (field.type === 'file') values.Template = field.files[0];
      else if (field.type === 'number') {
        if (field.value && field.validity.valid) values[field.name] = field.valueAsNumber;
      } else values[field.name] = field.value.trim();
    }
    return Object.freeze(values);
  }
  function open() {
    if (form) return form.parentNode.showModal();
    const dialog = document.createElement('dialog');
    dialog.id = 'wordLayout';
    dialog.setAttribute('aria-labelledby','wordLayoutTitle');
    form = document.createElement('form');
    form.method = 'dialog';
    const toggle = key => `<label><input type="checkbox" name="${key}" ${defaults[key]?'checked':''}>${label(key)}</label>`;
    const text = key => `<label class="wide">${label(key)}<input name="${key}" maxlength="180" placeholder="${label('Auto')}"></label>`;
    const number = (key,min,max,unit = 'pt',step = 1) =>
      `<label>${label(key)} ${unit}<input name="${key}" type="number" min="${min}" max="${max}" step="${step}" value="${defaults[key] ?? ''}" placeholder="${label('Auto')}"></label>`;
    const group = (key,...fields) => `<fieldset><legend>${label(key)}</legend>${fields.join('')}</fieldset>`;
    form.innerHTML = `<h2 id="wordLayoutTitle">${label('Layout')}</h2>` +
      group('Typography',text('Font'),number('FontSize',8,20,'pt',0.5),number('Line',100,220,'%'),
        number('Before',0,36),number('After',0,36),toggle('Indent')) +
      group('Cover',toggle('Cover'),toggle('CoverQuote'),
        `<label class="wide">${label('Template')}<input name="Template" type="file" accept=".docx,.png,.jpg,.jpeg"></label>
        <button type="button" id="clearWordCover">${label('Clear')}</button>`,
        text('Title'),text('Subtitle'),text('Details')) +
      group('Navigation',toggle('Contents'),number('Depth',1,3,''),toggle('PageNumbers'),toggle('RunningTitle'),
        toggle('Chapter'),toggle('Landscape'),toggle('Captions'),toggle('Equations')) +
      group('Tables',toggle('HeaderFill'),toggle('Repeat'),toggle('Banded'),number('PadX',1,18),number('PadY',0,12)) +
      `<footer><button type="reset">${label('Reset')}</button><button type="submit">${label('Done')}</button></footer>`;
    form.elements.Template.addEventListener('change', () => {
      if (form.elements.Template.files.length) form.elements.Cover.checked = true;
    });
    form.querySelector('#clearWordCover').addEventListener('click', () => {form.elements.Template.value = '';});
    dialog.append(form);
    document.body.append(dialog);
    dialog.showModal();
  }
  if (button) button.addEventListener('click', open);

  const MiB = 1024*1024;
  // Stop inflating at the limit, even for a forged central-directory size.
  function boundedPart(zip, name, limit) {
    return new Promise((resolve,reject) => {
      const file = zip.file(name);
      if (!file) return reject(new Error('Missing part'));
      const parts = [];
      let size = 0;
      const stream = file.internalStream('uint8array');
      stream.on('data', chunk => {
        size += chunk.length;
        if (size > limit) {
          stream.pause();
          reject(new Error('Oversized part'));
        } else parts.push(chunk);
      }).on('error', reject).on('end', () => resolve(new Blob(parts))).resume();
    });
  }
  async function coverPicture(file) {
    if (file.size > 32*MiB) throw new Error();
    if (/\.docx$/i.test(file.name)) {
      const zip = await JSZip.loadAsync(file);
      const read = async (name,limit) => {
        const source = await (await boundedPart(zip,name,limit)).text();
        if (/<!DOCTYPE/i.test(source)) throw new Error();
        return new DOMParser().parseFromString(source,'application/xml');
      };
      const doc = await read('word/document.xml',6*MiB);
      const rels = await read('word/_rels/document.xml.rels',MiB);
      const elements = (node,key) => node.getElementsByTagNameNS('*',key);
      let id, lastParagraph;
      for (const item of elements(elements(doc,'body')[0],'*')) {
        if (lastParagraph && !lastParagraph.contains(item)) break;
        if (item.localName === 'sectPr') {
          lastParagraph = item.parentElement?.parentElement;
          continue;
        }
        if (item.localName === 'lastRenderedPageBreak' ||
            (item.localName === 'br' && item.getAttribute('w:type') === 'page')) break;
        if (!['inline','anchor'].includes(item.localName)) continue;
        const extent = elements(item,'extent')[0];
        const w = Number(extent?.getAttribute('cx')), h = Number(extent?.getAttribute('cy'));
        if (w >= 4000000 && h >= 6000000 && h >= w) {
          id = elements(item,'blip')[0]?.getAttributeNS('http://schemas.openxmlformats.org/officeDocument/2006/relationships','embed');
          if (id) break;
        }
      }
      const rel = [...elements(rels,'Relationship')].find(r => r.getAttribute('Id') === id && id);
      const target = rel?.getAttribute('Target')?.replace(/^\/word\//,'');
      if (!/^media\/[^/:\\]+$/.test(target) || rel.getAttribute('TargetMode') === 'External' ||
          !rel.getAttribute('Type')?.endsWith('/image')) throw new Error();
      file = await boundedPart(zip,'word/'+target,16*MiB);
    }
    if (file.size > 16*MiB) throw new Error();
    const bytes = new Uint8Array(await file.arrayBuffer());
    const ext = bytes[0] === 137 && bytes[1] === 80 ? 'png' :
      bytes[0] === 255 && bytes[1] === 216 ? 'jpeg' : '';
    if (!ext) throw new Error();
    const image = await createImageBitmap(file);
    const area = image.width*image.height;
    image.close();
    if (!area || area > 40000000) throw new Error();
    return {bytes,ext};
  }
  async function artwork(settings) {
    if (!settings.Cover || !settings.Template) return null;
    try { return await coverPicture(settings.Template); }
    catch { throw new Error(label('Error')); }
  }
  window.MarkionWordLayout = Object.freeze({label,snapshot,artwork});
})();
