//! Hand-rolled internationalization (i18n) for Markion.
//!
//! Matches the project's minimal-dependency style: no external crate, just an
//! enum of compile-time-checked message keys, a [`Language`] selector, and two
//! lookup functions ([`t`] for static labels, [`tf`] for templates with
//! positional `{0}`/`{1}`/... arguments). Adding a new language is a matter of
//! extending the `match` arms; missing a translation site is a compile error.
//!
//! Only user-visible UI chrome is translated. Document content (the welcome
//! Markdown, user files) is left untouched.

use crate::model::SidebarTab;

pub mod delivery;
mod ko;

/// Short labels shared by the writing controls and contextual menus.
#[derive(Clone, Copy, Debug)]
pub enum DesktopMsg {
    Visual,
    Source,
    Split,
    Read,
    Resume,
    Here,
    NoHeadings,
    NoOutline,
    Selection,
    Copy,
    Cut,
    Delete,
    Object,
    Duplicate,
    Convert,
    Diagram,
    Math,
    Code,
    Width,
    Full,
    ShowSource,
    HideSource,
    First,
    Last,
    Scope,
    Typography,
    Saving,
}

pub fn desktop_t(language: Language, msg: DesktopMsg) -> &'static str {
    let strings = match msg {
        DesktopMsg::Visual => [
            "Visual",
            "可视化",
            "視覺化",
            "ビジュアル",
            "Visuel",
            "Visuell",
            "Visual",
            "시각 편집",
        ],
        DesktopMsg::Source => [
            "Source",
            "源码",
            "原始碼",
            "ソース",
            "Source",
            "Quelltext",
            "Código",
            "소스",
        ],
        DesktopMsg::Split => [
            "Split", "分栏", "分欄", "分割", "Divisé", "Geteilt", "Dividir", "분할",
        ],
        DesktopMsg::Read => [
            "Read", "阅读", "閱讀", "閲覧", "Lecture", "Lesen", "Leer", "읽기",
        ],
        DesktopMsg::Resume => [
            "Resume editing",
            "返回编辑",
            "返回編輯",
            "編集に戻る",
            "Reprendre",
            "Weiter bearbeiten",
            "Volver a editar",
            "편집으로 돌아가기",
        ],
        DesktopMsg::Here => [
            "Edit here",
            "从这里编辑",
            "從這裡編輯",
            "ここから編集",
            "Modifier ici",
            "Hier bearbeiten",
            "Editar aquí",
            "여기서 편집",
        ],
        DesktopMsg::NoHeadings => [
            "No headings yet",
            "本文暂无标题",
            "本文暫無標題",
            "見出しがありません",
            "Aucun titre",
            "Keine Überschriften",
            "Sin encabezados",
            "제목이 없습니다",
        ],
        DesktopMsg::NoOutline => [
            "No outline for this file type",
            "此类文件不支持大纲",
            "此類檔案不支援大綱",
            "このファイルにはアウトラインがありません",
            "Plan indisponible pour ce fichier",
            "Keine Gliederung für diese Datei",
            "Este archivo no admite esquema",
            "이 파일에는 개요가 없습니다",
        ],
        DesktopMsg::Selection => [
            "Selection",
            "已选文字",
            "已選文字",
            "選択範囲",
            "Sélection",
            "Auswahl",
            "Selección",
            "선택 영역",
        ],
        DesktopMsg::Copy => [
            "Copy selection",
            "复制选区",
            "複製選取範圍",
            "選択範囲をコピー",
            "Copier la sélection",
            "Auswahl kopieren",
            "Copiar selección",
            "선택 영역 복사",
        ],
        DesktopMsg::Cut => [
            "Cut selection",
            "剪切选区",
            "剪下選取範圍",
            "選択範囲を切り取り",
            "Couper la sélection",
            "Auswahl ausschneiden",
            "Cortar selección",
            "선택 영역 잘라내기",
        ],
        DesktopMsg::Delete => [
            "Delete selection",
            "删除选区",
            "刪除選取範圍",
            "選択範囲を削除",
            "Supprimer la sélection",
            "Auswahl löschen",
            "Eliminar selección",
            "선택 영역 삭제",
        ],
        DesktopMsg::Object => [
            "This {0}",
            "此{0}",
            "此{0}",
            "この{0}",
            "Bloc · {0}",
            "Block · {0}",
            "Bloque · {0}",
            "이 {0}",
        ],
        DesktopMsg::Duplicate => [
            "Duplicate",
            "创建副本",
            "建立副本",
            "複製を作成",
            "Dupliquer",
            "Duplizieren",
            "Duplicar",
            "사본 만들기",
        ],
        DesktopMsg::Convert => [
            "Convert to",
            "转换为",
            "轉換為",
            "変換",
            "Convertir en",
            "Umwandeln in",
            "Convertir en",
            "변환",
        ],
        DesktopMsg::Diagram => [
            "Diagram",
            "图表",
            "圖表",
            "図表",
            "Diagramme",
            "Diagramm",
            "Diagrama",
            "다이어그램",
        ],
        DesktopMsg::Math => [
            "Display formula",
            "块公式",
            "區塊公式",
            "数式ブロック",
            "Formule",
            "Formel",
            "Fórmula",
            "수식 블록",
        ],
        DesktopMsg::Code => [
            "Code block",
            "代码块",
            "程式碼區塊",
            "コードブロック",
            "Bloc de code",
            "Codeblock",
            "Bloque de código",
            "코드 블록",
        ],
        DesktopMsg::Width => [
            "Page width",
            "页宽",
            "頁寬",
            "ページ幅",
            "Largeur",
            "Seitenbreite",
            "Ancho de página",
            "페이지 너비",
        ],
        DesktopMsg::Full => [
            "Full width",
            "全宽",
            "全寬",
            "全幅",
            "Pleine largeur",
            "Volle Breite",
            "Ancho completo",
            "전체 너비",
        ],
        DesktopMsg::ShowSource => [
            "Show source",
            "查看源码",
            "檢視原始碼",
            "ソースを表示",
            "Afficher le code",
            "Quelltext zeigen",
            "Mostrar código",
            "소스 보기",
        ],
        DesktopMsg::HideSource => [
            "Hide source",
            "收起源码",
            "收合原始碼",
            "ソースを隠す",
            "Masquer le code",
            "Quelltext ausblenden",
            "Ocultar código",
            "소스 숨기기",
        ],
        DesktopMsg::First => [
            "Already first",
            "已是第一块",
            "已是第一個區塊",
            "先頭です",
            "Déjà en tête",
            "Bereits am Anfang",
            "Ya es el primero",
            "이미 첫 블록입니다",
        ],
        DesktopMsg::Last => [
            "Already last",
            "已是最后一块",
            "已是最後一個區塊",
            "末尾です",
            "Déjà en dernier",
            "Bereits am Ende",
            "Ya es el último",
            "이미 마지막 블록입니다",
        ],
        DesktopMsg::Typography => [
            "Typography…",
            "详细排版…",
            "詳細排版…",
            "組版設定…",
            "Typographie…",
            "Typografie…",
            "Tipografía…",
            "조판 설정…",
        ],
        DesktopMsg::Saving => [
            "Saving…",
            "保存中…",
            "儲存中…",
            "保存中…",
            "Enregistrement…",
            "Speichern…",
            "Guardando…",
            "저장 중…",
        ],
        DesktopMsg::Scope => [
            "Line spacing also applies to source",
            "行距也应用于源码",
            "行距也套用至原始碼",
            "行間はソースにも適用",
            "Interligne partagé avec la source",
            "Zeilenabstand gilt auch für Quelltext",
            "Interlineado compartido con el código",
            "줄 간격은 소스에도 적용됩니다",
        ],
    };
    strings[match language {
        Language::En => 0,
        Language::ZhHans => 1,
        Language::ZhHant => 2,
        Language::Ja => 3,
        Language::Fr => 4,
        Language::De => 5,
        Language::Es => 6,
        Language::Ko => 7,
    }]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ContextMenuMsg {
    Paragraph,
    Heading,
    Table,
    Image,
    Block,
    Insert,
    ScaleImage,
    Copy,
    Cut,
    Duplicate,
    Delete,
    MoveUp,
    MoveDown,
    AddBelow,
    ImageAlt,
    ImageUrl,
    CalloutNote,
    CalloutTip,
    CalloutImportant,
    CalloutWarning,
    CalloutCaution,
    FormatBlock,
    AddDividerBelow,
    AddTableBelow,
    InsertBelow,
    WrapTableInQuote,
    DuplicateTable,
    EqualizeColumnWidths,
}

pub fn context_menu_t(language: Language, message: ContextMenuMsg) -> &'static str {
    let labels: &[&str; 28] = match language {
        Language::Ko => &[
            "문단",
            "제목",
            "표",
            "이미지",
            "블록",
            "삽입",
            "이미지 크기 조절",
            "{0} 복사",
            "{0} 잘라내기",
            "{0} 복제",
            "{0} 삭제",
            "{0} 위로 이동",
            "{0} 아래로 이동",
            "{0} 아래에 문단 삽입",
            "대체 텍스트",
            "이미지 URL",
            "참고 콜아웃",
            "팁 콜아웃",
            "중요 콜아웃",
            "경고 콜아웃",
            "주의 콜아웃",
            "블록 서식 지정",
            "{0} 아래에 구분선 삽입",
            "{0} 아래에 표 삽입",
            "아래에 삽입",
            "표를 인용문으로 감싸기",
            "표 사본 만들기",
            "열 너비 균등 분배",
        ],
        Language::En => &[
            "Paragraph",
            "Heading",
            "Table",
            "Image",
            "Block",
            "Insert",
            "Scale Image",
            "Copy {0}",
            "Cut {0}",
            "Duplicate {0}",
            "Delete {0}",
            "Move {0} Up",
            "Move {0} Down",
            "Insert Paragraph Below {0}",
            "Alternative text",
            "Image URL",
            "Note Callout",
            "Tip Callout",
            "Important Callout",
            "Warning Callout",
            "Caution Callout",
            "Format Block",
            "Insert Divider Below {0}",
            "Insert Table Below {0}",
            "Insert Below",
            "Wrap in Quote",
            "Make a Table Copy",
            "Equalize Column Widths",
        ],
        Language::ZhHans => &[
            "段落",
            "标题",
            "表格",
            "图片",
            "块",
            "插入",
            "缩放图片",
            "复制{0}",
            "剪切{0}",
            "复制{0}副本",
            "删除{0}",
            "上移{0}",
            "下移{0}",
            "在{0}下方插入段落",
            "替代文字",
            "图片地址",
            "高亮块 · 备注",
            "高亮块 · 提示",
            "高亮块 · 重要",
            "高亮块 · 警告",
            "高亮块 · 注意",
            "设置格式",
            "在{0}下方插入分隔线",
            "在{0}下方插入表格",
            "在下方插入",
            "包进引用",
            "制作表格副本",
            "均分列宽",
        ],
        Language::ZhHant => &[
            "段落",
            "標題",
            "表格",
            "圖片",
            "區塊",
            "插入",
            "縮放圖片",
            "複製{0}",
            "剪下{0}",
            "建立{0}副本",
            "刪除{0}",
            "上移{0}",
            "下移{0}",
            "在{0}下方插入段落",
            "替代文字",
            "圖片位址",
            "高亮區塊 · 備註",
            "高亮區塊 · 提示",
            "高亮區塊 · 重要",
            "高亮區塊 · 警告",
            "高亮區塊 · 注意",
            "設定格式",
            "在{0}下方插入分隔線",
            "在{0}下方插入表格",
            "在下方插入",
            "包進引用",
            "建立表格副本",
            "均分欄寬",
        ],
        Language::Ja => &[
            "段落",
            "見出し",
            "表",
            "画像",
            "ブロック",
            "挿入",
            "画像の拡大縮小",
            "{0}をコピー",
            "{0}を切り取り",
            "{0}を複製",
            "{0}を削除",
            "{0}を上へ移動",
            "{0}を下へ移動",
            "{0}の下に段落を挿入",
            "代替テキスト",
            "画像の URL",
            "注記ブロック",
            "ヒントブロック",
            "重要ブロック",
            "警告ブロック",
            "注意ブロック",
            "書式設定",
            "{0}の下に区切り線を挿入",
            "{0}の下に表を挿入",
            "下に挿入",
            "表を引用で囲む",
            "表の複製を作成",
            "列幅を均等にする",
        ],
        Language::Fr => &[
            "Paragraphe",
            "Titre",
            "Tableau",
            "Image",
            "Bloc",
            "Insérer",
            "Redimensionner l’image",
            "Copier : {0}",
            "Couper : {0}",
            "Dupliquer : {0}",
            "Supprimer : {0}",
            "Déplacer vers le haut : {0}",
            "Déplacer vers le bas : {0}",
            "Insérer un paragraphe sous : {0}",
            "Texte alternatif",
            "Adresse de l’image",
            "Encadré de note",
            "Encadré de conseil",
            "Encadré important",
            "Encadré d’avertissement",
            "Encadré de prudence",
            "Mise en forme",
            "Insérer un séparateur sous : {0}",
            "Insérer un tableau sous : {0}",
            "Insérer en dessous",
            "Encadrer dans une citation",
            "Créer une copie du tableau",
            "Égaliser la largeur des colonnes",
        ],
        Language::De => &[
            "Absatz",
            "Überschrift",
            "Tabelle",
            "Bild",
            "Block",
            "Einfügen",
            "Bild skalieren",
            "{0} kopieren",
            "{0} ausschneiden",
            "{0} duplizieren",
            "{0} löschen",
            "{0} nach oben",
            "{0} nach unten",
            "Absatz unter {0} einfügen",
            "Alternativtext",
            "Bildadresse",
            "Hinweisblock",
            "Tippblock",
            "Wichtiger Hinweisblock",
            "Warnungsblock",
            "Vorsichtsblock",
            "Block formatieren",
            "Trennlinie unter {0} einfügen",
            "Tabelle unter {0} einfügen",
            "Darunter einfügen",
            "Tabelle als Zitat einrücken",
            "Tabellenkopie erstellen",
            "Spaltenbreiten angleichen",
        ],
        Language::Es => &[
            "Párrafo",
            "Encabezado",
            "Tabla",
            "Imagen",
            "Bloque",
            "Insertar",
            "Escalar imagen",
            "Copiar {0}",
            "Cortar {0}",
            "Duplicar {0}",
            "Eliminar {0}",
            "Subir {0}",
            "Bajar {0}",
            "Insertar párrafo debajo de {0}",
            "Texto alternativo",
            "Dirección de la imagen",
            "Bloque de nota",
            "Bloque de consejo",
            "Bloque importante",
            "Bloque de advertencia",
            "Bloque de precaución",
            "Dar formato",
            "Insertar separador debajo de {0}",
            "Insertar tabla debajo de {0}",
            "Insertar debajo",
            "Incluir tabla en una cita",
            "Crear una copia de la tabla",
            "Igualar ancho de columnas",
        ],
    };
    labels[message as usize]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ImageMsg {
    Tab,
    Policies,
    LocalFiles,
    Clipboard,
    RemoteFiles,
    Keep,
    Copy,
    Save,
    Download,
    Upload,
    Resources,
    Directory,
    ResolvedDirectory,
    Provider,
    Disabled,
    PicGoHttp,
    PicGoCore,
    CustomCommand,
    Endpoint,
    Program,
    ConfigFile,
    Arguments,
    Timeout,
    TestUpload,
    ChooseFile,
    InsertFile,
    InsertUrl,
    UploadSelected,
    SaveSelected,
    UploadDocument,
    SaveDocument,
    EditImage,
    Width,
    Alignment,
    EditSource,
}

pub fn image_t(language: Language, message: ImageMsg) -> &'static str {
    const EN: [&str; 35] = [
        "Images",
        "Insertion policies",
        "Local files",
        "Clipboard images",
        "Remote images",
        "Keep",
        "Copy",
        "Save",
        "Download",
        "Upload",
        "Resource folder",
        "Directory template",
        "Resolved for this document",
        "Uploader",
        "Disabled",
        "PicGo HTTP",
        "PicGo Core",
        "Custom command",
        "Endpoint",
        "Program",
        "Config file",
        "Arguments",
        "Timeout",
        "Test upload",
        "Choose file…",
        "Insert Image from File…",
        "Insert Image from URL…",
        "Upload Selected Image",
        "Save Selected Image Locally",
        "Upload Document Images",
        "Save Document Images Locally",
        "Edit image",
        "Width",
        "Alignment",
        "Edit image source",
    ];
    const ZH_HANS: [&str; 35] = [
        "图片",
        "插入策略",
        "本地文件",
        "剪贴板图片",
        "网络图片",
        "保留原位置",
        "复制",
        "保存",
        "下载",
        "上传",
        "资源文件夹",
        "目录模板",
        "当前文档解析结果",
        "上传器",
        "禁用",
        "PicGo HTTP",
        "PicGo Core",
        "自定义命令",
        "端点",
        "程序",
        "配置文件",
        "参数",
        "超时",
        "测试上传",
        "选择文件…",
        "从文件插入图片…",
        "从 URL 插入图片…",
        "上传所选图片",
        "将所选图片保存到本地",
        "上传全文图片",
        "将全文图片保存到本地",
        "编辑图片",
        "宽度",
        "对齐",
        "编辑图片源码",
    ];
    const ZH_HANT: [&str; 35] = [
        "圖片",
        "插入策略",
        "本機檔案",
        "剪貼簿圖片",
        "網路圖片",
        "保留原位置",
        "複製",
        "儲存",
        "下載",
        "上傳",
        "資源資料夾",
        "目錄範本",
        "目前文件解析結果",
        "上傳器",
        "停用",
        "PicGo HTTP",
        "PicGo Core",
        "自訂命令",
        "端點",
        "程式",
        "設定檔",
        "參數",
        "逾時",
        "測試上傳",
        "選擇檔案…",
        "從檔案插入圖片…",
        "從 URL 插入圖片…",
        "上傳所選圖片",
        "將所選圖片儲存到本機",
        "上傳全文圖片",
        "將全文圖片儲存到本機",
        "編輯圖片",
        "寬度",
        "對齊",
        "編輯圖片原始碼",
    ];
    const JA: [&str; 35] = [
        "画像",
        "挿入ポリシー",
        "ローカルファイル",
        "クリップボード画像",
        "リモート画像",
        "そのまま",
        "コピー",
        "保存",
        "ダウンロード",
        "アップロード",
        "リソースフォルダー",
        "ディレクトリテンプレート",
        "現在の文書での解決先",
        "アップローダー",
        "無効",
        "PicGo HTTP",
        "PicGo Core",
        "カスタムコマンド",
        "エンドポイント",
        "プログラム",
        "設定ファイル",
        "引数",
        "タイムアウト",
        "テストアップロード",
        "ファイルを選択…",
        "ファイルから画像を挿入…",
        "URL から画像を挿入…",
        "選択画像をアップロード",
        "選択画像をローカル保存",
        "文書内画像をアップロード",
        "文書内画像をローカル保存",
        "画像を編集",
        "幅",
        "配置",
        "画像ソースを編集",
    ];
    const FR: [&str; 35] = [
        "Images",
        "Règles d’insertion",
        "Fichiers locaux",
        "Images du presse-papiers",
        "Images distantes",
        "Conserver",
        "Copier",
        "Enregistrer",
        "Télécharger",
        "Téléverser",
        "Dossier de ressources",
        "Modèle de dossier",
        "Résultat pour ce document",
        "Service d’envoi",
        "Désactivé",
        "PicGo HTTP",
        "PicGo Core",
        "Commande personnalisée",
        "Point d’accès",
        "Programme",
        "Fichier de configuration",
        "Arguments",
        "Délai",
        "Tester l’envoi",
        "Choisir un fichier…",
        "Insérer une image depuis un fichier…",
        "Insérer une image depuis une URL…",
        "Téléverser l’image sélectionnée",
        "Enregistrer l’image sélectionnée",
        "Téléverser les images du document",
        "Enregistrer les images du document",
        "Modifier l’image",
        "Largeur",
        "Alignement",
        "Modifier la source de l’image",
    ];
    const DE: [&str; 35] = [
        "Bilder",
        "Einfügerichtlinien",
        "Lokale Dateien",
        "Zwischenablagebilder",
        "Remote-Bilder",
        "Beibehalten",
        "Kopieren",
        "Speichern",
        "Herunterladen",
        "Hochladen",
        "Ressourcenordner",
        "Ordnervorlage",
        "Für dieses Dokument aufgelöst",
        "Uploader",
        "Deaktiviert",
        "PicGo HTTP",
        "PicGo Core",
        "Benutzerdefinierter Befehl",
        "Endpunkt",
        "Programm",
        "Konfigurationsdatei",
        "Argumente",
        "Zeitlimit",
        "Upload testen",
        "Datei auswählen…",
        "Bild aus Datei einfügen…",
        "Bild aus URL einfügen…",
        "Ausgewähltes Bild hochladen",
        "Ausgewähltes Bild lokal speichern",
        "Dokumentbilder hochladen",
        "Dokumentbilder lokal speichern",
        "Bild bearbeiten",
        "Breite",
        "Ausrichtung",
        "Bildquelle bearbeiten",
    ];
    const ES: [&str; 35] = [
        "Imágenes",
        "Políticas de inserción",
        "Archivos locales",
        "Imágenes del portapapeles",
        "Imágenes remotas",
        "Conservar",
        "Copiar",
        "Guardar",
        "Descargar",
        "Subir",
        "Carpeta de recursos",
        "Plantilla de carpeta",
        "Resultado para este documento",
        "Cargador",
        "Desactivado",
        "PicGo HTTP",
        "PicGo Core",
        "Comando personalizado",
        "Punto de acceso",
        "Programa",
        "Archivo de configuración",
        "Argumentos",
        "Tiempo límite",
        "Probar subida",
        "Elegir archivo…",
        "Insertar imagen desde archivo…",
        "Insertar imagen desde URL…",
        "Subir imagen seleccionada",
        "Guardar imagen seleccionada",
        "Subir imágenes del documento",
        "Guardar imágenes del documento",
        "Editar imagen",
        "Ancho",
        "Alineación",
        "Editar origen de imagen",
    ];
    let catalog = match language {
        Language::Ko => &[
            "이미지",
            "삽입 정책",
            "로컬 파일",
            "클립보드 이미지",
            "원격 이미지",
            "유지",
            "복사",
            "저장",
            "다운로드",
            "업로드",
            "리소스 폴더",
            "폴더 템플릿",
            "현재 문서에 적용된 경로",
            "업로더",
            "사용 안 함",
            "PicGo HTTP",
            "PicGo Core",
            "사용자 명령",
            "엔드포인트",
            "실행 프로그램",
            "설정 파일",
            "인수",
            "시간 제한",
            "업로드 테스트",
            "파일 선택…",
            "파일에서 이미지 삽입…",
            "URL에서 이미지 삽입…",
            "선택한 이미지 업로드",
            "선택한 이미지 로컬 저장",
            "문서 이미지 업로드",
            "문서 이미지 로컬 저장",
            "이미지 편집",
            "너비",
            "정렬",
            "이미지 소스 편집",
        ],
        Language::En => &EN,
        Language::ZhHans => &ZH_HANS,
        Language::ZhHant => &ZH_HANT,
        Language::Ja => &JA,
        Language::Fr => &FR,
        Language::De => &DE,
        Language::Es => &ES,
    };
    catalog[message as usize]
}

/// Visual Edit table row/column handle menus and edge add strips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum TableMsg {
    InsertAbove,
    InsertBelow,
    InsertLeft,
    InsertRight,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Duplicate,
    ClearContents,
    DeleteRow,
    DeleteColumn,
    AddRow,
    AddColumn,
    TableUpdated,
}

pub fn table_t(language: Language, message: TableMsg) -> &'static str {
    const EN: [&str; 18] = [
        "Insert above",
        "Insert below",
        "Insert left",
        "Insert right",
        "Move up",
        "Move down",
        "Move left",
        "Move right",
        "Align left",
        "Align center",
        "Align right",
        "Duplicate",
        "Clear contents",
        "Delete row",
        "Delete column",
        "Add row",
        "Add column",
        "Table updated",
    ];
    const ZH_HANS: [&str; 18] = [
        "在上方插入",
        "在下方插入",
        "在左侧插入",
        "在右侧插入",
        "上移",
        "下移",
        "左移",
        "右移",
        "左对齐",
        "居中对齐",
        "右对齐",
        "复制",
        "清空内容",
        "删除行",
        "删除列",
        "添加行",
        "添加列",
        "表格已更新",
    ];
    const ZH_HANT: [&str; 18] = [
        "在上方插入",
        "在下方插入",
        "在左側插入",
        "在右側插入",
        "上移",
        "下移",
        "左移",
        "右移",
        "靠左對齊",
        "置中對齊",
        "靠右對齊",
        "複製",
        "清除內容",
        "刪除列",
        "刪除欄",
        "新增列",
        "新增欄",
        "表格已更新",
    ];
    const JA: [&str; 18] = [
        "上に挿入",
        "下に挿入",
        "左に挿入",
        "右に挿入",
        "上へ移動",
        "下へ移動",
        "左へ移動",
        "右へ移動",
        "左揃え",
        "中央揃え",
        "右揃え",
        "複製",
        "内容をクリア",
        "行を削除",
        "列を削除",
        "行を追加",
        "列を追加",
        "表を更新しました",
    ];
    const FR: [&str; 18] = [
        "Insérer au-dessus",
        "Insérer en dessous",
        "Insérer à gauche",
        "Insérer à droite",
        "Monter",
        "Descendre",
        "Déplacer à gauche",
        "Déplacer à droite",
        "Aligner à gauche",
        "Centrer",
        "Aligner à droite",
        "Dupliquer",
        "Effacer le contenu",
        "Supprimer la ligne",
        "Supprimer la colonne",
        "Ajouter une ligne",
        "Ajouter une colonne",
        "Tableau mis à jour",
    ];
    const DE: [&str; 18] = [
        "Oben einfügen",
        "Unten einfügen",
        "Links einfügen",
        "Rechts einfügen",
        "Nach oben",
        "Nach unten",
        "Nach links",
        "Nach rechts",
        "Linksbündig",
        "Zentriert",
        "Rechtsbündig",
        "Duplizieren",
        "Inhalt löschen",
        "Zeile löschen",
        "Spalte löschen",
        "Zeile hinzufügen",
        "Spalte hinzufügen",
        "Tabelle aktualisiert",
    ];
    const ES: [&str; 18] = [
        "Insertar arriba",
        "Insertar abajo",
        "Insertar a la izquierda",
        "Insertar a la derecha",
        "Subir",
        "Bajar",
        "Mover a la izquierda",
        "Mover a la derecha",
        "Alinear a la izquierda",
        "Centrar",
        "Alinear a la derecha",
        "Duplicar",
        "Borrar contenido",
        "Eliminar fila",
        "Eliminar columna",
        "Añadir fila",
        "Añadir columna",
        "Tabla actualizada",
    ];
    let catalog = match language {
        Language::Ko => &[
            "위에 삽입",
            "아래에 삽입",
            "왼쪽에 삽입",
            "오른쪽에 삽입",
            "위로 이동",
            "아래로 이동",
            "왼쪽으로 이동",
            "오른쪽으로 이동",
            "왼쪽 정렬",
            "가운데 정렬",
            "오른쪽 정렬",
            "복제",
            "내용 지우기",
            "행 삭제",
            "열 삭제",
            "행 추가",
            "열 추가",
            "표가 업데이트되었습니다",
        ],
        Language::En => &EN,
        Language::ZhHans => &ZH_HANS,
        Language::ZhHant => &ZH_HANT,
        Language::Ja => &JA,
        Language::Fr => &FR,
        Language::De => &DE,
        Language::Es => &ES,
    };
    catalog[message as usize]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ImageRecoveryMsg {
    Operations,
    Recovery,
    Cancel,
    Discard,
    CopyUrl,
    RevealFile,
}

pub fn image_recovery_t(language: Language, message: ImageRecoveryMsg) -> &'static str {
    let catalog: &[&str; 6] = match language {
        Language::Ko => &[
            "이미지 작업",
            "복구",
            "취소",
            "버리기",
            "URL 복사",
            "파일 위치 열기",
        ],
        Language::En => &[
            "Image operations",
            "Recovery",
            "Cancel",
            "Discard",
            "Copy URL",
            "Reveal file",
        ],
        Language::ZhHans => &["图片任务", "恢复", "取消", "丢弃", "复制 URL", "显示文件"],
        Language::ZhHant => &["圖片作業", "復原", "取消", "捨棄", "複製 URL", "顯示檔案"],
        Language::Ja => &[
            "画像操作",
            "復元",
            "キャンセル",
            "破棄",
            "URL をコピー",
            "ファイルを表示",
        ],
        Language::Fr => &[
            "Opérations d’image",
            "Récupération",
            "Annuler",
            "Supprimer",
            "Copier l’URL",
            "Afficher le fichier",
        ],
        Language::De => &[
            "Bildvorgänge",
            "Wiederherstellung",
            "Abbrechen",
            "Verwerfen",
            "URL kopieren",
            "Datei anzeigen",
        ],
        Language::Es => &[
            "Operaciones de imagen",
            "Recuperación",
            "Cancelar",
            "Descartar",
            "Copiar URL",
            "Mostrar archivo",
        ],
    };
    catalog[message as usize]
}

/// Startup-failure report shown outside GPUI (stderr and an OS dialog), so it
/// must stay plain text. Placeholders: `RendererLinux` `{0}` = troubleshooting
/// guide URL, `Details` `{0}` = error text, `LogDirectory` `{0}` = log path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum StartupFailureMsg {
    Title,
    RendererLinux,
    RendererGeneric,
    SoftwareFallbackFailed,
    Generic,
    Details,
    LogDirectory,
}

pub fn startup_failure_tf(language: Language, message: StartupFailureMsg, args: &[&str]) -> String {
    let catalog: &[&str; 7] = match language {
        Language::Ko => &[
            "Markion을 시작할 수 없습니다",
            "Markion에서 창을 표시할 수 있는 Vulkan 또는 OpenGL 어댑터를 초기화하지 못했습니다.\n\n해결 방법:\n- 그래픽 카드의 Vulkan 드라이버를 설치하세요. GPU가 없는 컴퓨터에는 Mesa 소프트웨어 드라이버를 설치하세요 (Debian/Ubuntu/Fedora: mesa-vulkan-drivers, Arch: vulkan-swrast).\n- 드라이버를 직접 지정하려면 VK_DRIVER_FILES=/path/to/driver_icd.json 환경 변수로 Markion을 시작하세요 (이전 Vulkan 로더에서는 VK_ICD_FILENAMES).\n- 오래된 드라이버 매니페스트나 충돌하는 암시적 레이어가 있다면 VK_LOADER_DRIVERS_DISABLE 또는 VK_LOADER_LAYERS_DISABLE로 비활성화하세요.\n- 공식 DEB와 AppImage에 포함된 소프트웨어 드라이버를 사용하려면 MARKION_SOFTWARE_VULKAN=1로 실행하세요.\n\n전체 안내: {0}",
            "Markion의 그래픽 렌더러를 시작하지 못했습니다. 그래픽 드라이버를 업데이트하고 다시 시도하세요.",
            "Markion에 포함된 소프트웨어 Vulkan 드라이버도 시작하지 못했습니다.",
            "Markion 시작에 실패했습니다.",
            "세부 정보: {0}",
            "로그 파일: {0}",
        ],
        Language::En => &[
            "Markion cannot start",
            "Markion could not initialize a Vulkan or OpenGL adapter for this window.\n\nTo fix this:\n- Install the Vulkan driver for your graphics card, or Mesa's software driver on machines without a GPU (Debian/Ubuntu/Fedora: mesa-vulkan-drivers, Arch: vulkan-swrast).\n- To force a specific driver, start Markion with VK_DRIVER_FILES=/path/to/driver_icd.json (VK_ICD_FILENAMES on older Vulkan loaders).\n- If a stale driver manifest or a crashing implicit layer is installed, disable it with VK_LOADER_DRIVERS_DISABLE or VK_LOADER_LAYERS_DISABLE.\n- For the official DEB or AppImage, set MARKION_SOFTWARE_VULKAN=1 to use the bundled software driver.\n\nFull guide: {0}",
            "Markion could not start its graphics renderer. Update your graphics driver and try again.",
            "The software Vulkan driver bundled with Markion could not start either.",
            "Markion failed to start.",
            "Details: {0}",
            "Log files: {0}",
        ],
        Language::ZhHans => &[
            "Markion 无法启动",
            "Markion 无法为此窗口初始化可用的 Vulkan 或 OpenGL 图形适配器。\n\n解决方法：\n- 安装显卡对应的 Vulkan 驱动；没有 GPU 的机器可安装 Mesa 软件驱动（Debian/Ubuntu/Fedora：mesa-vulkan-drivers，Arch：vulkan-swrast）。\n- 如需强制使用某个驱动，请以 VK_DRIVER_FILES=/path/to/driver_icd.json 启动 Markion（较旧的 Vulkan 加载器使用 VK_ICD_FILENAMES）。\n- 如果系统中有失效的驱动清单或会崩溃的隐式层，可用 VK_LOADER_DRIVERS_DISABLE 或 VK_LOADER_LAYERS_DISABLE 将其禁用。\n- 使用官方 DEB 或 AppImage 时，可设置 MARKION_SOFTWARE_VULKAN=1 启用内置软件驱动。\n\n完整指南：{0}",
            "Markion 无法启动图形渲染器。请更新显卡驱动后重试。",
            "Markion 自带的 Vulkan 软件驱动也无法启动。",
            "Markion 启动失败。",
            "详细信息：{0}",
            "日志文件：{0}",
        ],
        Language::ZhHant => &[
            "Markion 無法啟動",
            "Markion 無法為此視窗初始化可用的 Vulkan 或 OpenGL 圖形介面卡。\n\n解決方法：\n- 安裝顯示卡對應的 Vulkan 驅動程式；沒有 GPU 的電腦可安裝 Mesa 軟體驅動程式（Debian/Ubuntu/Fedora：mesa-vulkan-drivers，Arch：vulkan-swrast）。\n- 如需強制使用特定驅動程式，請以 VK_DRIVER_FILES=/path/to/driver_icd.json 啟動 Markion（較舊的 Vulkan 載入器使用 VK_ICD_FILENAMES）。\n- 若系統中有失效的驅動程式清單或會當機的隱含層，可用 VK_LOADER_DRIVERS_DISABLE 或 VK_LOADER_LAYERS_DISABLE 將其停用。\n- 使用官方 DEB 或 AppImage 時，可設定 MARKION_SOFTWARE_VULKAN=1 啟用內建軟體驅動程式。\n\n完整指南：{0}",
            "Markion 無法啟動圖形算繪器。請更新顯示卡驅動程式後再試一次。",
            "Markion 內建的 Vulkan 軟體驅動程式也無法啟動。",
            "Markion 啟動失敗。",
            "詳細資訊：{0}",
            "記錄檔：{0}",
        ],
        Language::Ja => &[
            "Markion を起動できません",
            "Markion はこのウィンドウで使用できる Vulkan または OpenGL アダプターを初期化できませんでした。\n\n対処方法:\n- グラフィックス カード用の Vulkan ドライバーをインストールしてください。GPU のないマシンでは Mesa のソフトウェア ドライバーを使用できます (Debian/Ubuntu/Fedora: mesa-vulkan-drivers、Arch: vulkan-swrast)。\n- 特定のドライバーを強制するには、VK_DRIVER_FILES=/path/to/driver_icd.json を指定して Markion を起動します (古い Vulkan ローダーでは VK_ICD_FILENAMES)。\n- 古いドライバー マニフェストやクラッシュする暗黙レイヤーがある場合は、VK_LOADER_DRIVERS_DISABLE または VK_LOADER_LAYERS_DISABLE で無効にしてください。\n- 公式の DEB または AppImage では、MARKION_SOFTWARE_VULKAN=1 を設定すると同梱のソフトウェアドライバーを使用できます。\n\n詳しいガイド: {0}",
            "Markion はグラフィックス レンダラーを起動できませんでした。グラフィックス ドライバーを更新してから、もう一度お試しください。",
            "Markion に同梱のソフトウェア Vulkan ドライバーも起動できませんでした。",
            "Markion を起動できませんでした。",
            "詳細: {0}",
            "ログ ファイル: {0}",
        ],
        Language::Fr => &[
            "Impossible de démarrer Markion",
            "Markion n’a pas pu initialiser d’adaptateur Vulkan ou OpenGL pour cette fenêtre.\n\nPour corriger ce problème :\n- Installez le pilote Vulkan de votre carte graphique, ou le pilote logiciel de Mesa sur les machines sans GPU (Debian/Ubuntu/Fedora : mesa-vulkan-drivers, Arch : vulkan-swrast).\n- Pour forcer un pilote précis, lancez Markion avec VK_DRIVER_FILES=/path/to/driver_icd.json (VK_ICD_FILENAMES avec les anciens chargeurs Vulkan).\n- Si un manifeste de pilote obsolète ou une couche implicite qui plante est installé, désactivez-le avec VK_LOADER_DRIVERS_DISABLE ou VK_LOADER_LAYERS_DISABLE.\n- Avec le DEB ou l’AppImage officiel, définissez MARKION_SOFTWARE_VULKAN=1 pour utiliser le pilote logiciel fourni.\n\nGuide complet : {0}",
            "Markion n’a pas pu démarrer son moteur de rendu graphique. Mettez à jour votre pilote graphique, puis réessayez.",
            "Le pilote Vulkan logiciel fourni avec Markion n’a pas pu démarrer non plus.",
            "Markion n’a pas pu démarrer.",
            "Détails : {0}",
            "Fichiers journaux : {0}",
        ],
        Language::De => &[
            "Markion kann nicht starten",
            "Markion konnte für dieses Fenster keinen Vulkan- oder OpenGL-Adapter initialisieren.\n\nSo beheben Sie das Problem:\n- Installieren Sie den Vulkan-Treiber Ihrer Grafikkarte oder auf Rechnern ohne GPU den Software-Treiber von Mesa (Debian/Ubuntu/Fedora: mesa-vulkan-drivers, Arch: vulkan-swrast).\n- Um einen bestimmten Treiber zu erzwingen, starten Sie Markion mit VK_DRIVER_FILES=/path/to/driver_icd.json (VK_ICD_FILENAMES bei älteren Vulkan-Loadern).\n- Ist ein veraltetes Treibermanifest oder eine abstürzende implizite Ebene installiert, deaktivieren Sie sie mit VK_LOADER_DRIVERS_DISABLE oder VK_LOADER_LAYERS_DISABLE.\n- Setzen Sie bei der offiziellen DEB- oder AppImage-Version MARKION_SOFTWARE_VULKAN=1, um den mitgelieferten Softwaretreiber zu verwenden.\n\nVollständige Anleitung: {0}",
            "Markion konnte seinen Grafik-Renderer nicht starten. Aktualisieren Sie Ihren Grafiktreiber und versuchen Sie es erneut.",
            "Auch der mit Markion gelieferte Software-Vulkan-Treiber konnte nicht starten.",
            "Markion konnte nicht gestartet werden.",
            "Details: {0}",
            "Protokolldateien: {0}",
        ],
        Language::Es => &[
            "Markion no puede iniciarse",
            "Markion no pudo inicializar un adaptador Vulkan u OpenGL para esta ventana.\n\nPara solucionarlo:\n- Instale el controlador Vulkan de su tarjeta gráfica o, en equipos sin GPU, el controlador por software de Mesa (Debian/Ubuntu/Fedora: mesa-vulkan-drivers, Arch: vulkan-swrast).\n- Para forzar un controlador concreto, inicie Markion con VK_DRIVER_FILES=/path/to/driver_icd.json (VK_ICD_FILENAMES con cargadores Vulkan antiguos).\n- Si hay instalado un manifiesto de controlador obsoleto o una capa implícita que falla, desactívelo con VK_LOADER_DRIVERS_DISABLE o VK_LOADER_LAYERS_DISABLE.\n- En los paquetes oficiales DEB y AppImage, establezca MARKION_SOFTWARE_VULKAN=1 para usar el controlador por software incluido.\n\nGuía completa: {0}",
            "Markion no pudo iniciar su motor de renderizado gráfico. Actualice el controlador gráfico e inténtelo de nuevo.",
            "El controlador Vulkan por software incluido con Markion tampoco pudo iniciarse.",
            "Markion no pudo iniciarse.",
            "Detalles: {0}",
            "Archivos de registro: {0}",
        ],
    };
    substitute(catalog[message as usize], args)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ImageStatusMsg {
    NoAtSelection,
    NoEligible,
    Processing,
    Summary,
    GenericProcessing,
    TargetChanged,
    WorkspaceBusy,
    OperationFailed,
}

pub fn image_status_tf(language: Language, message: ImageStatusMsg, args: &[&str]) -> String {
    let catalog: &[&str; 8] = match language {
        Language::Ko => &[
            "현재 선택 영역에 이미지가 없습니다",
            "처리할 수 있는 이미지 없음 ({0}개 건너뜀)",
            "이미지 참조 {0}개 처리 중 (고유 이미지 {1}개)…",
            "이미지: 적용 {0}개, 실패 {1}개, 미적용 {2}개",
            "이미지 처리 중…",
            "이미지가 준비되었지만 삽입 대상이 변경되었습니다",
            "이미지가 준비되었습니다. 작업 공간이 사용 중입니다",
            "이미지 작업 실패: {0}",
        ],
        Language::En => &[
            "No image at the current selection",
            "No eligible images ({0} skipped)",
            "Processing {0} image occurrences ({1} unique)…",
            "Images: {0} applied, {1} failed, {2} unapplied",
            "Processing images…",
            "Images are ready, but the insertion target changed",
            "Images are ready; the workspace is busy",
            "Image operation failed: {0}",
        ],
        Language::ZhHans => &[
            "当前位置没有图片",
            "没有可处理的图片（已跳过 {0} 个）",
            "正在处理 {0} 个图片引用（{1} 个唯一输入）…",
            "图片：已应用 {0}，失败 {1}，未应用 {2}",
            "正在处理图片…",
            "图片已就绪，但插入位置已改变",
            "图片已就绪；工作区正忙",
            "图片任务失败：{0}",
        ],
        Language::ZhHant => &[
            "目前位置沒有圖片",
            "沒有可處理的圖片（已略過 {0} 個）",
            "正在處理 {0} 個圖片參照（{1} 個唯一輸入）…",
            "圖片：已套用 {0}，失敗 {1}，未套用 {2}",
            "正在處理圖片…",
            "圖片已就緒，但插入位置已變更",
            "圖片已就緒；工作區忙碌中",
            "圖片作業失敗：{0}",
        ],
        Language::Ja => &[
            "現在の選択位置に画像がありません",
            "処理できる画像がありません（{0} 件をスキップ）",
            "{0} 件の画像参照を処理中（入力 {1} 件）…",
            "画像: 適用 {0}、失敗 {1}、未適用 {2}",
            "画像を処理中…",
            "画像の準備後に挿入先が変更されました",
            "画像の準備は完了しましたがワークスペースが使用中です",
            "画像操作に失敗しました: {0}",
        ],
        Language::Fr => &[
            "Aucune image à la sélection",
            "Aucune image admissible ({0} ignorée(s))",
            "Traitement de {0} occurrence(s), {1} entrée(s) unique(s)…",
            "Images : {0} appliquée(s), {1} échec(s), {2} non appliquée(s)",
            "Traitement des images…",
            "Les images sont prêtes, mais la cible a changé",
            "Les images sont prêtes ; l’espace de travail est occupé",
            "Échec de l’opération d’image : {0}",
        ],
        Language::De => &[
            "Kein Bild an der aktuellen Auswahl",
            "Keine geeigneten Bilder ({0} übersprungen)",
            "{0} Bildvorkommen werden verarbeitet ({1} eindeutig)…",
            "Bilder: {0} angewendet, {1} fehlgeschlagen, {2} nicht angewendet",
            "Bilder werden verarbeitet…",
            "Bilder sind bereit, aber das Einfügeziel wurde geändert",
            "Bilder sind bereit; der Arbeitsbereich ist belegt",
            "Bildvorgang fehlgeschlagen: {0}",
        ],
        Language::Es => &[
            "No hay una imagen en la selección actual",
            "No hay imágenes aptas ({0} omitidas)",
            "Procesando {0} referencias de imagen ({1} únicas)…",
            "Imágenes: {0} aplicadas, {1} fallidas, {2} sin aplicar",
            "Procesando imágenes…",
            "Las imágenes están listas, pero cambió el destino",
            "Las imágenes están listas; el espacio de trabajo está ocupado",
            "Falló la operación de imagen: {0}",
        ],
    };
    let mut result = catalog[message as usize].to_owned();
    for (index, value) in args.iter().enumerate() {
        result = result.replace(&format!("{{{index}}}"), value);
    }
    result
}

/// Supported interface languages. Add a variant here and fill in the `match`
/// arms in [`t`] / [`tf`] / [`shortcut_catalog`] to ship a new language.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    /// Simplified Chinese (简体中文). Persisted as `zh-hans`; also accepts the
    /// legacy aliases `zh` / `chs` / `zh-cn` / `chinese` for backwards compat.
    ZhHans,
    /// Traditional Chinese (繁體中文). Persisted as `zh-hant`.
    ZhHant,
    Ja,
    Fr,
    De,
    Es,
    Ko,
}

impl Language {
    /// Stable, lowercase persistence code written to the preferences file.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhHans => "zh-hans",
            Self::ZhHant => "zh-hant",
            Self::Ja => "ja",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Es => "es",
            Self::Ko => "ko",
        }
    }

    /// Parse a preference value back into a [`Language`]. Unknown / empty
    /// values fall back to [`Language::default`] (English), mirroring how
    /// `sidebar_tab` and other prefs tolerate forward-compat values.
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "zh" | "chs" | "zh-cn" | "zh-hans" | "chinese" => Self::ZhHans,
            "zh-hant" | "zh-tw" | "zh-hk" | "cht" | "traditional chinese" => Self::ZhHant,
            "ja" | "jp" | "japanese" | "jpn" => Self::Ja,
            "fr" | "francais" | "français" | "french" | "fra" => Self::Fr,
            "de" | "deutsch" | "german" | "ger" | "deu" => Self::De,
            "es" | "espanol" | "español" | "spanish" | "spa" => Self::Es,
            "ko" | "ko-kr" | "kor" | "korean" | "한국어" => Self::Ko,
            // English is the safe default for anything unrecognised.
            _ => Self::En,
        }
    }

    /// Native display name used in the View → Language submenu (the name is
    /// always shown in its own script, following common OS conventions).
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
            Self::Ja => "日本語",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::Ko => "한국어",
        }
    }

    /// All selectable languages, in display order. The two Chinese variants
    /// sit next to each other so users can pick their script at a glance.
    pub fn all() -> &'static [Language] {
        &[
            Self::En,
            Self::ZhHans,
            Self::ZhHant,
            Self::De,
            Self::Es,
            Self::Fr,
            Self::Ja,
            Self::Ko,
        ]
    }
}

/// Compile-time-checked UI message keys. One variant per distinct user-visible
/// string. Dynamic bits (paths, counts) are interpolated via [`tf`] using
/// `{0}` / `{1}` placeholders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    // --- Menu bar titles ---
    MenuFile,
    MenuEdit,
    MenuView,
    MenuParagraph,
    CompactApplicationMenu,
    CompactAllMenus,
    PrefPanelCompactInterface,
    PrefPanelInterfaceZoom,
    PrefPanelCompactTranslucency,
    CompactShowSidebar,
    CompactHideSidebar,
    MenuFormat,
    MenuExport,
    MenuRepository,
    MenuHelp,

    // --- File menu items ---
    ItemNew,
    ItemOpen,
    ItemOpenFolder,
    ItemOpenRecent,
    ItemOpenRecentEmpty,
    ItemClearRecentFiles,
    ItemSave,
    ItemSaveAs,
    ItemSaveToPath,
    MacSavePathHint,
    MacSavePathInvalid,
    ItemGitSyncSetup,
    ItemGitSyncNow,
    ItemGitResolveConflict,
    /// Open a fresh empty document in a new tab.
    ItemNewTab,
    /// Open a file chosen from a dialog in a new tab.
    ItemOpenInNewTab,
    ItemCloseTab,
    ItemNextTab,
    ItemPrevTab,
    ItemExit,

    // --- Edit menu items ---
    ItemUndo,
    ItemRedo,
    ItemCopy,
    ItemCut,
    ItemPaste,
    ItemPastePlain,
    ItemSelectAll,

    // Preview context menu
    ItemPreviewCopyPlain,
    ItemPreviewCopyMarkdown,
    ItemPreviewCopyHtml,
    ItemPreviewSelectAll,
    ItemPreviewCopyLinkAddress,
    ItemCopyCode,

    // Tab-bar context menu
    ItemTabClose,
    ItemTabCloseOthers,
    ItemTabCloseToTheRight,
    ItemTabRename,
    ItemTabCopyPath,
    ItemTabRevealInFileManager,

    // --- View menu items ---
    ItemToggleView,
    ItemSourceSplitPreview,
    ItemVisualEditMode,
    ItemReadMode,
    ItemToggleSidebar,
    ItemFiles,
    ItemOutline,
    ItemFocusMode,
    ItemTypewriterMode,
    ItemCodeLineNumbers,
    ItemFind,
    ItemReplace,
    ItemFindNext,
    ItemFindPrevious,
    /// "Cycle theme" action in the View menu.
    ItemCycleTheme,
    /// "Language" submenu header inside View.
    ItemLanguage,

    // --- Format menu items ---
    ItemBold,
    ItemItalic,
    ItemInlineCode,
    ItemStrikethrough,
    ItemUnderline,
    ItemInlineMath,
    ItemSuperscript,
    ItemSubscript,
    ItemClearFormatting,
    ShowOutlinePane,
    HideOutlinePane,
    ContextTableRow,
    ContextTableColumn,
    ItemLink,
    ItemImage,
    ItemParagraph,
    ItemH1,
    ItemH2,
    ItemH3,
    ItemH4,
    ItemH5,
    ItemH6,
    ItemBullets,
    ItemNumbers,
    ItemTask,
    ItemQuote,
    ItemCodeFence,
    ItemFormatTable,
    ItemAddTableRow,
    ItemDeleteTableRow,
    ItemMoveRowUp,
    ItemMoveRowDown,
    ItemAddTableColumn,
    ItemDeleteTableColumn,

    // --- Export menu items ---
    ItemExportMarkdown,
    ItemExportHtml,
    ItemExportPlainHtml,
    ItemExportPdf,
    ItemExportLatex,
    ItemExportDocx,
    ItemExportPng,
    ItemExportJpeg,
    ItemPublishWechat,
    ItemOrganizeLocalImages,

    // --- Help menu items ---
    ItemPreferences,
    ItemResetPreferences,
    ItemKeyboardShortcuts,
    ItemCheckForUpdates,
    ItemMarkdownReference,
    EmptyDraftPrompt,
    ItemExamplesTemplates,
    ExamplesGalleryGuides,
    ExamplesGalleryTemplates,
    ExamplesGalleryClose,
    StatusExamplesMissing,
    ItemReportIssue,
    ItemOnlineDocs,
    ItemAboutMarkion,

    // --- Panel / tab labels ---
    LabelEditor,
    LabelPreview,
    /// Generic "Files" sidebar tab header.
    LabelFiles,
    /// Generic "Outline" sidebar tab header.
    LabelOutline,
    /// "Table" preview block toolbar heading.
    LabelTable,
    /// Collapsed Visual Edit YAML front-matter header label.
    LabelYaml,
    /// Compact Visual Edit control that deletes the entire table.
    VisualTableDeleteTable,
    LabelImageAlt,
    LabelImageDestination,
    LabelImageTitle,
    /// Editable code-fence language label in Visual Edit (caret-owned header).
    CodeLanguage,
    CodePlainText,
    CodeLanguageHint,
    CodeUseLanguage,

    // --- Search panel ---
    SearchFind,
    SearchReplace,
    SearchPrev,
    SearchNext,
    SearchAll,
    /// Literal (non-regex) search toggle label.
    SearchLiteral,
    /// Regex search toggle label, shown as ".*".
    SearchRegexMark,
    /// Case-insensitive toggle label, shown as "aa".
    SearchCaseInsensitiveMark,
    /// Case-sensitive toggle label, shown as "Aa".
    SearchCaseSensitiveMark,
    /// "{current}/{total}" progress summary, e.g. "2/5".
    SearchProgress,
    SearchClose,
    SearchMoveGrip,
    SearchMatchCase,
    SearchUseRegex,
    SearchReplaceCurrent,
    SearchReplaceAll,
    SearchUpdating,
    SearchInvalidRegex,
    SearchReadReplaceUnavailable,
    StatusCaseSensitiveFind,
    StatusCaseInsensitiveFind,

    // --- Status bar: static ---
    StatusReady,
    StatusRecoveryAvailable,
    StatusRecoveredDocument,
    StatusRecoveryDiscarded,
    StatusWaitingFileTreeConfirm,
    StatusOpenCanceled,
    StatusOpenFolderCanceled,
    StatusJumpedToHeading,
    StatusNewDocument,
    StatusOpening,
    StatusImageLoading,
    StatusImageActionUnavailable,
    StatusOpeningFolder,
    StatusChoosingSaveLocation,
    MacSaveLocationHint,
    StatusEditMode,
    StatusVisualEditMode,
    StatusSplitPreviewMode,
    StatusReadMode,
    StatusSidebarShown,
    StatusSidebarHidden,
    StatusOutlineShown,
    StatusOutlineHidden,
    StatusFileTreeShown,
    StatusFileTreeHidden,
    StatusFilteringFiles,
    StatusFileTreeRefreshed,
    /// {0}=new path.
    StatusFileTreeDuplicated,
    /// {0}=error.
    StatusFileTreeDuplicateFailed,
    StatusSelectTreeEntryFirst,
    StatusSaveBeforeRename,
    StatusSaveBeforeMove,
    StatusWaitingDeleteConfirm,
    StatusDeleteCanceled,
    StatusAboutMarkion,
    StatusMarkdownReference,
    PrefPanelUpdatesSection,
    PrefPanelAutomaticUpdateDownloads,
    PrefPanelUpdateCheckHint,
    PrefPanelManualUpdateHint,
    StatusUpdateReady,
    StatusUpdateInstalling,
    DialogUpdateReadyTitle,
    DialogUpdateReadyDetail,
    DialogButtonRestartAndUpdate,
    StatusUpdateChecking,
    StatusUpdateUpToDate,
    StatusUpdateAvailable,
    StatusUpdateCheckFailed,
    StatusUpdateDownloading,
    StatusUpdateInstallFailed,
    StatusUpdateInstalledRestart,
    StatusKeyboardShortcuts,
    StatusUndo,
    StatusNothingToUndo,
    StatusRedo,
    StatusNothingToRedo,
    StatusNoFormattingChange,
    StatusNoTableAtCursor,
    StatusTableAlreadyFormatted,
    StatusWaitingConfirm,
    StatusCanceled,
    StatusExitingMarkion,
    StatusWaitingExitConfirm,
    StatusExitCanceled,
    StatusWaitingQuitConfirm,
    StatusEditingFindQuery,
    StatusEditingReplacement,
    StatusEditing,
    StatusIndentedSelection,
    StatusOutdentedSelection,
    StatusNothingToIndent,
    StatusNothingToOutdent,
    StatusNoEdit,
    StatusClipboardEmpty,
    StatusCopiedSelection,
    StatusCopiedPreviewPlain,
    StatusCopiedPreviewMarkdown,
    StatusCopiedPreviewHtml,
    StatusCopiedLinkAddress,
    StatusCodeCopied,
    StatusPreviewSelectedAll,
    StatusNothingToCopy,
    StatusCutSelection,
    StatusNothingToCut,
    StatusComposing,
    StatusSelectedTreeEntry,
    StatusNoMatchSelected,
    StatusReplacedCurrent,
    StatusNoMatchesToReplace,
    StatusFindQueryEmpty,
    StatusNoMatches,

    // --- Format / table edit success status ---
    StatusFmtBold,
    StatusFmtItalic,
    StatusFmtInlineCode,
    StatusFmtLink,
    StatusFmtImage,
    StatusFmtParagraph,
    /// {0}=level number, e.g. "Heading 1".
    StatusFmtHeading,
    StatusFmtBulletedList,
    StatusFmtNumberedList,
    StatusFmtTaskList,
    StatusFmtBlockQuote,
    StatusFmtCodeBlock,
    StatusFmtFormatTable,
    StatusFmtAddRow,
    StatusFmtDeleteRow,
    StatusFmtMoveRowUp,
    StatusFmtMoveRowDown,
    StatusFmtAddColumn,
    StatusFmtDeleteColumn,
    StatusFocusModeOn,
    StatusFocusModeOff,
    StatusTypewriterModeOn,
    StatusTypewriterModeOff,
    StatusCodeLineNumbersOn,
    StatusCodeLineNumbersOff,
    StatusRegexFind,
    StatusLiteralFind,
    StatusPreferences,
    StatusWaitingPreferenceResetConfirm,
    StatusPreferencesReset,
    StatusPreviewAdaptiveWidthOn,
    StatusPreviewAdaptiveWidthOff,
    /// Status: Sync scroll enabled.
    StatusSyncScrollOn,
    /// Status: Sync scroll disabled.
    StatusSyncScrollOff,
    /// Status: hidden files/folders are now shown in the file tree.
    StatusShowHiddenFilesOn,
    /// Status: hidden files/folders are now hidden in the file tree.
    StatusShowHiddenFilesOff,
    /// Status: source-code files are now shown in the file tree.
    StatusShowCodeFilesOn,
    /// Status: source-code files are now hidden in the file tree.
    StatusShowCodeFilesOff,
    /// Status: Visual Edit keeps inline syntax hidden.
    StatusStableVisualInlineOn,
    /// Status: Visual Edit reveals inline syntax at the caret again.
    StatusStableVisualInlineOff,
    /// Status: non-explicit opens now replace the current tab when safe.
    StatusOpenInCurrentTabOn,
    /// Status: non-explicit opens now always append a new tab.
    StatusOpenInCurrentTabOff,
    /// Status: Markdown delimiter auto-pair enabled.
    StatusMarkdownAutoPairOn,
    /// Status: Markdown delimiter auto-pair disabled.
    StatusMarkdownAutoPairOff,
    /// Silent save-to-file enabled.
    StatusSilentSaveOn,
    /// Silent save-to-file disabled (recovery-only).
    StatusSilentSaveOff,
    /// Auto-save delay changed. {0}=seconds.
    StatusAutoSaveDelay,
    /// {0}=logical pixel value — source-editor font size changed.
    StatusEditorFontSize,
    /// {0}=logical pixel value — rendered-document font size changed.
    StatusRenderedFontSize,
    /// {0}=logical pixel value — rendered paragraph spacing changed.
    StatusParagraphSpacing,
    StatusLineSpacing,
    /// Status: code display theme switched to Light.
    StatusCodeThemeLight,
    /// Status: code display theme switched to Dark.
    StatusCodeThemeDark,
    /// Status: long code lines soft-wrap inside the block.
    StatusCodeWrapOn,
    /// Status: code blocks no longer wrap; horizontal scrolling applies.
    StatusCodeWrapOff,
    /// {0}=logical pixel value — code font size changed.
    StatusCodeFontSize,
    /// Status: code size cleared, follows the reading size again.
    StatusCodeFontSizeFollowReading,
    StatusPreferenceResetCanceled,
    StatusLanguageSet,
    StatusRecentFilesCleared,
    StatusPublishingOpening,
    StatusPublishingOpened,
    StatusOrganizeRequiresSave,
    StatusOrganizeNothingToDo,
    StatusOrganizeWaitingConfirm,
    StatusOrganizeCanceled,

    // --- Status bar: dynamic (use tf) ---
    /// {0}=organized count.
    StatusOrganizeCompleted,
    /// {0}=organized count, {1}=failed count.
    StatusOrganizePartial,
    /// {0}=branch name — persistent status-bar repository context.
    StatusContextBranch,
    /// {0}=Unicode-scalar character count.
    StatusContextCharacters,
    /// {0}=whitespace-delimited word count.
    StatusContextWords,
    /// {0}=one-based line, {1}=one-based Unicode-scalar column.
    StatusContextLineColumn,
    /// {0}=path
    StatusUnsupportedFile,
    /// {0}=path, {1}=error
    StatusImageUnavailable,
    /// {0}=err — "Recovery failed: {err}"
    StatusRecoveryFailed,
    /// {0}=path — "Opened {path}"
    StatusOpened,
    /// {0}=err — "Open failed: {err}"
    StatusOpenFailed,
    /// {0}=path — "Opened folder {path}"
    StatusOpenedFolder,
    /// {0}=path — a recent workspace root is no longer a directory.
    StatusWorkspaceFolderMissing,
    /// {0}=err — "Open folder failed: {err}"
    StatusOpenFolderFailed,
    /// {0}=path — "Auto-saved {path}"
    StatusAutoSaved,
    /// {0}=path — "Recovery saved {path}"
    StatusRecoverySaved,
    /// {0}=err — "Auto-save failed: {err}"
    StatusAutoSaveFailed,
    /// {0}=err — "Find failed: {err}"
    StatusFindFailed,
    /// {0}=err — "Preferences save failed: {err}"
    StatusPreferencesSaveFailed,
    /// {0}=err — "Sample theme save failed: {err}"
    StatusSampleThemeSaveFailed,
    /// {0}=path — "Saved {path}"
    StatusSaved,
    /// {0}=err — "Save failed: {err}"
    StatusSaveFailed,
    StatusGitSyncRunning,
    StatusGitSyncComplete,
    StatusGitSyncFailed,
    StatusGitSyncNotConfigured,
    StatusGitSyncConfigured,
    StatusGitIncoming,
    StatusGitAuthenticationPaused,
    StatusGitWorkspaceUpdating,
    /// {0}=root, {1}=branch, {2}=pending count.
    DialogGitSyncSetupDetail,
    /// {0}=repository-relative path.
    DialogGitConflictDetail,
    /// "Save canceled"
    StatusSaveCanceled,
    /// "Export canceled"
    StatusExportCanceled,
    /// {0}=ext — "Choosing .{ext} export location..."
    StatusChoosingExportLocation,
    /// Status line while remote export images are prefetched.
    StatusFetchingExportImages,
    /// {0}=path — "Exported {path}"
    StatusExported,
    /// {0}=path — PDF/DOCX produced by the pandoc engine
    StatusExportedEngine,
    /// {0}=path — PDF/DOCX produced by the built-in writer
    StatusExportedBuiltin,
    /// {0}=path — built-in writer used because the pandoc binary was missing
    StatusExportedBuiltinPandocMissing,
    /// {0}=path — built-in writer used because pandoc conversion failed
    StatusExportedBuiltinConversionFailed,
    /// Export backend preference set to the built-in writer
    StatusExportBackendBuiltin,
    /// Export backend preference set to pandoc
    StatusExportBackendPandoc,
    /// Pandoc path preference reset to the system PATH lookup
    StatusExportPandocPathReset,
    /// {0}=path — pandoc program path set
    StatusExportPandocPathSet,
    /// {0}=path — Word reference template set
    StatusExportReferenceDocSet,
    /// Word reference template reset to the bundled default
    StatusExportReferenceDocReset,
    /// {0}=err — "Export failed: {err}"
    StatusExportFailed,
    /// {0}=err — local publishing workspace setup/start failure.
    StatusPublishSetupFailed,
    /// {0}=err — default-browser dispatch failure.
    StatusPublishLaunchFailed,
    /// {0}=path — "Created {path}"
    StatusCreated,
    /// {0}=err — "Create file failed: {err}"
    StatusCreateFileFailed,
    /// {0}=err — "Create folder failed: {err}"
    StatusCreateFolderFailed,
    /// {0}=path — "Renamed to {path}"
    StatusRenamedTo,
    /// {0}=err — "Rename failed: {err}"
    StatusRenameFailed,
    /// {0}=path — "Deleted {path}"
    StatusDeleted,
    /// {0}=err — "Delete failed: {err}"
    StatusDeleteFailed,
    /// {0}=path — "Shown in system file manager: {path}"
    StatusShownInFileManager,
    /// {0}=err — "Show in system file manager failed: {err}"
    StatusShowInFileManagerFailed,
    /// {0}=path — "Copied path: {path}"
    StatusCopiedPath,
    /// {0}=relative path — "Copied relative path: {path}"
    StatusCopiedRelativePath,
    /// {0}=err — "Could not copy the path: {err}"
    StatusCopyPathFailed,
    /// {0}=path — "Moved to {path}"
    StatusMovedTo,
    /// {0}=err — "Move failed: {err}"
    StatusMoveFailed,
    /// {0}=name — destination already has this name
    StatusMoveNameCollision,
    /// Drop target cannot receive the dragged entry.
    StatusMoveInvalid,
    /// {0}=theme label — "Theme: {theme}"
    StatusTheme,
    /// {0}=theme label — "Light theme: {theme}"
    StatusSystemLightTheme,
    /// {0}=theme label — "Dark theme: {theme}"
    StatusSystemDarkTheme,
    /// {0}=count — "{count} matches"
    StatusMatches,
    /// {0}=err — "Replace failed: {err}"
    StatusReplaceFailed,
    /// {0}=count — "Replaced {count} matches"
    StatusReplacedMatches,
    /// {0}=index {1}=total {2}=line {3}=col — "Match {i} of {n} at {line}:{col}"
    StatusMatchPosition,
    /// {0}=count — "{count} files visible"
    StatusFilesVisible,
    /// {0}=count — "{count} file matches"
    StatusFileMatches,

    // --- Dialogs ---
    DialogButtonOk,
    DialogButtonCancel,
    DialogButtonEnableGitSync,
    DialogButtonThisComputer,
    DialogButtonRemoteVersion,
    DialogButtonFinishMerge,
    DialogButtonFinishAndPush,
    DialogButtonAbortMerge,
    DialogButtonDiscard,
    DialogButtonDelete,
    DialogButtonReset,
    DialogButtonRestore,
    DialogButtonSave,
    DialogButtonDontSave,
    DialogButtonExitWithoutSaving,
    DialogButtonDiscardAndCloseTabs,
    DialogButtonKeepOpen,
    DialogButtonDownloadAndInstall,
    DialogButtonDownloadUpdate,
    DialogButtonDownloadManually,
    DialogButtonLater,

    /// About Markion dialog title.
    DialogAboutTitle,
    /// Markdown Reference overlay title.
    DialogMarkdownReferenceTitle,
    /// Markdown Reference overlay Kenhuang tutorial link label.
    DialogMarkdownReferenceTutorial,
    /// About version line. {0}=running version.
    DialogAboutVersion,
    /// About product description.
    DialogAboutDescription,
    /// About project-website link label.
    DialogAboutProjectWebsite,
    /// About GitHub-repository link label.
    DialogAboutGithub,
    /// About GitHub-star invitation.
    DialogAboutStarInvite,
    /// About GitHub-star link label.
    DialogAboutStarLink,
    /// Update check: up-to-date dialog title.
    DialogUpToDateTitle,
    /// Update check: up-to-date dialog body.
    DialogUpToDateDetail,
    /// Update check: newer version available dialog title.
    DialogUpdateAvailableTitle,
    /// Update-available detail body. {0}=new version.
    DialogUpdateAvailableDetail,
    /// Update check: failure dialog title.
    DialogUpdateCheckFailedTitle,
    /// Update-check failure body. {0}=error message.
    DialogUpdateCheckFailedDetail,
    /// Signed update is blocked by unsaved documents.
    DialogUpdateSaveFirstTitle,
    /// Signed update save-first explanation.
    DialogUpdateSaveFirstDetail,
    /// Signed update download, verification, or launch failure title.
    DialogUpdateInstallFailedTitle,
    /// Signed update failure body. {0}=error message.
    DialogUpdateInstallFailedDetail,
    /// AppImage update replaced the file but relaunch failed: title.
    DialogUpdateInstalledTitle,
    /// AppImage update replaced the file; manual restart required.
    DialogUpdateInstalledRestartDetail,
    /// Keyboard Shortcuts dialog title.
    DialogShortcutsTitle,
    /// Preferences dialog title.
    DialogPreferencesTitle,
    /// Preferences summary body. {0..11}=values, see preferences_detail().
    DialogPreferencesDetail,
    /// Restore-unsaved-document prompt title.
    DialogRestoreTitle,
    /// Restore-unsaved-document detail. {0}=path.
    DialogRestoreDetail,
    /// Discard-unsaved-changes prompt title (new / open / open-from-tree).
    DialogDiscardTitle,
    /// Discard detail for "new document". (static)
    DialogDiscardNewDetail,
    /// Discard detail for "open another document". (static)
    DialogDiscardOpenDetail,
    /// Discard detail for opening a tree file. {0}=path.
    DialogDiscardOpenTreeDetail,
    /// Exit with unsaved changes: three-way prompt title.
    DialogExitTitle,
    /// Exit with unsaved changes: detail. {0}=dirty document count.
    DialogExitDetail,
    /// Close-tab unsaved-changes prompt title. {0}=tab title.
    DialogCloseUnsavedTitle,
    /// Close-tab unsaved-changes detail. (static)
    DialogCloseUnsavedDetail,
    /// Kept-dirty-tabs title for Close Others / Close to the Right. (static)
    DialogCloseTabsDirtyTitle,
    /// Kept-dirty-tabs detail. {0}=count.
    DialogCloseTabsDirtyDetail,
    /// Delete-file prompt title.
    DialogDeleteTitle,
    /// Delete-file detail. {0}=path.
    DialogDeleteDetail,
    /// Recursive folder delete prompt title (shown as a second confirmation
    /// when the target is a non-empty folder).
    DialogDeleteFolderRecursiveTitle,
    /// Recursive folder delete detail. {0}=folder path.
    DialogDeleteFolderRecursiveDetail,
    /// Reset-preferences prompt title.
    DialogResetTitle,
    /// Reset-preferences detail. (static)
    DialogResetDetail,
    /// Organize-images prompt title.
    DialogOrganizeImagesTitle,
    /// Organize-images detail. {0}=count of images that will be copied.
    DialogOrganizeImagesDetail,
    /// Organize-images confirm button (destructive-free counterpart of
    /// DialogButtonDelete).
    DialogButtonOrganize,
    /// Path prompt labels (open / save / export).
    PromptOpenMarkdown,
    PromptOpenFolder,
    FileTypeMarkdown,
    FileTypeStyledHtml,
    FileTypePlainHtml,
    FileTypePdf,
    FileTypeLatex,
    FileTypeDocx,
    FileTypePng,
    FileTypeJpeg,

    // --- Built-in Word import ---
    ItemImportDocx,
    ItemCancelDocxImport,
    PromptImportDocx,
    ItemImportDocument,
    PromptImportDocument,
    FileTypeImportableDocument,
    StatusDocImportReading,
    StatusDocImportFailed,
    StatusDocImportEmpty,
    PromptSaveImportedMarkdown,
    StatusDocxImportReading,
    StatusDocxImportCanceled,
    StatusDocxImportFailed,
    StatusDocxImportSaving,
    StatusDocxImportSavedOpenFailed,
    StatusDocxImportSavedWithRemnants,
    StatusDocxImportDestinationOpen,
    DocxErrorRead,
    DocxErrorSourceTooLarge,
    DocxErrorMacroEnabled,
    DocxErrorEncrypted,
    DocxErrorLimitExceeded,
    DocxErrorDeadline,
    DocxErrorEmpty,
    DocxErrorInvalidDocument,
    DialogDocxImportTitle,
    DialogDocxImportSummary,
    DialogButtonSaveImport,
    DialogButtonOpenImportedDraft,
    DialogButtonContinueImport,
    DocxImportDraftTooLarge,
    DiagnosticInfo,
    DiagnosticFormattingLoss,
    DiagnosticContentLoss,
    DocxDiagLayoutNormalized,
    DocxDiagHeadingDepthReduced,
    DocxDiagNumberingNormalized,
    DocxDiagUnsafeHyperlink,
    DocxDiagMissingBookmark,
    DocxDiagMergedTableHtml,
    DocxDiagComplexTableSimplified,
    DocxDiagFloatingImageNormalized,
    DocxDiagMissingImage,
    DocxDiagUnsupportedImage,
    DocxDiagUnsupportedEquation,
    DocxDiagRevisionsAccepted,
    DocxDiagAmbiguousRevision,
    DocxDiagUnsupportedContent,
    DocxDiagExternalResourceBlocked,
    DocxDiagFieldResultPreserved,

    // --- File / outline summary strings shared by sidebar ---
    /// Word used for the "files" sidebar-tab summary token.
    SummaryFilesUnit,
    SummaryMatchesUnit,

    // --- File tree panel ---
    /// File-tree filter input placeholder (empty query).
    FileTreeFilterPlaceholder,
    /// File-tree filter input with an active query. {0}=query.
    FileTreeFilterActive,
    /// Root label fallback when the workspace name is unavailable.
    FileTreeWorkspaceFallback,
    /// "{count} more entries hidden" hint when the visible list is capped.
    /// {0}=hidden count.
    FileTreeMoreHidden,
    /// Empty-state placeholder shown in the Files panel while no file is open
    /// (the welcome document) and the tree has not been scanned yet.
    FileTreeEmptyState,
    /// Empty-state heading when recent workspaces can be switched to.
    FileTreeRecentWorkspaces,
    FileTreeContextOpen,
    FileTreeContextOpenInNewTab,
    FileTreeContextCreateFile,
    FileTreeContextCreateFolder,
    FileTreeContextRename,
    FileTreeContextDuplicate,
    /// Localized copy-name marker inserted as `{stem} - {marker}{ext}`.
    FileTreeDuplicateMarker,
    FileTreeContextDelete,
    FileTreeContextShowInFileManager,
    FileTreeContextCopyPath,
    FileTreeContextCopyRelativePath,
    FileTreeContextRefresh,
    FileTreeContextFilterFiles,
    /// Inline name-prompt label prefix shown as "Name: <buffer>".
    FileTreeNamePromptLabel,
    /// Status hint while the name prompt is open and being edited.
    StatusNamingEntry,
    /// Status warning when the user confirms an empty name (no entry created).
    StatusNameRequired,

    // --- Preferences summary tokens ---
    /// "on" indicator in the preferences summary.
    PrefOn,
    /// "off" indicator in the preferences summary.
    PrefOff,
    /// "hidden" indicator for the sidebar row.
    PrefSidebarHidden,
    /// "{name} (custom)" theme label. {0}=theme name.
    CustomThemeLabel,

    // --- Preferences panel ---
    /// Preferences panel title ("Preferences").
    PrefPanelTitle,
    /// Section header for the theme grid.
    PrefPanelThemeSection,
    PrefPanelFollowSystemAppearance,
    PrefPanelSystemLightTheme,
    PrefPanelSystemDarkTheme,
    /// Section header for the language row.
    PrefPanelLanguageSection,
    /// Section header for the other-settings summary.
    PrefPanelOtherSection,
    PrefPanelStartupSection,
    PrefPanelStartupRestore,
    PrefPanelStartupBlank,
    PrefPanelStartupFile,
    PrefPanelStartupFolder,
    PrefPanelStartupHint,
    StatusConfiguredStartupUnavailable,
    /// Section header for document typography controls.
    QuickOpen,
    QuickCommands,
    QuickHeadings,
    QuickNoMatches,
    QuickPin,
    QuickUnpin,
    QuickPinned,
    RememberReading,
    ForgetReading,
    ReturnToPlace,
    LongForm,
    Measure,
    OriginalWidth,
    TryStyle,
    WritingSample,
    Immersive,
    ExitImmersive,
    FindPreference,
    NoPreference,
    PrefPanelTypographySection,
    /// Auto-save section title in Preferences → General.
    PrefPanelAutoSaveSection,
    PrefPanelGitSection,
    PrefPanelGitBackgroundCheck,
    /// Silent save-to-file toggle label.
    PrefPanelSilentSave,
    /// Auto-save inactivity delay row label.
    PrefPanelAutoSaveDelay,
    /// Source-editor font-size row label.
    PrefPanelEditorFontSize,
    /// Rendered-document font-size row label.
    PrefPanelRenderedFontSize,
    /// Rendered paragraph-spacing row label.
    PrefPanelParagraphSpacing,
    PrefPanelLineSpacing,
    /// Source-editor font-family row label.
    PrefPanelEditorFontFamily,
    /// Rendered-document font-family row label.
    PrefPanelRenderedFontFamily,
    /// Code-surface font-family row label.
    PrefPanelCodeFontFamily,
    /// Font control state that follows the active theme's font. {0}=effective family name.
    PrefPanelFontFollowTheme,
    /// Button that clears an explicit font choice back to follow-theme.
    PrefPanelFontFollowThemeAction,
    /// Button that starts editing a font family.
    PrefPanelFontChangeAction,
    /// Advisory warning when a font family is not among installed fonts.
    PrefPanelFontNotInstalled,
    /// Status line after a font family was applied. {0}=slot label, {1}=family.
    StatusFontFamilyApplied,
    /// Status line after a slot was set back to follow-theme. {0}=slot label.
    StatusFontFamilyFollowTheme,
    /// "Focus mode" row label in the other-settings summary.
    PrefPanelFocusMode,
    /// "Typewriter mode" row label.
    PrefPanelTypewriterMode,
    /// "Code line numbers" row label.
    PrefPanelCodeLineNumbers,
    PrefCompactSpacing,
    PrefVisualSourceLines,
    PrefReadOutlineFollow,
    StatusReadingUnits,
    StatusSourceCounts,
    /// Section header for code-block display controls on the Appearance tab.
    PrefPanelCodeSection,
    /// Code highlight theme (Light/Dark) row label.
    PrefPanelCodeTheme,
    /// "Light" code highlight theme choice.
    PrefPanelCodeThemeLight,
    /// "Dark" code highlight theme choice.
    PrefPanelCodeThemeDark,
    /// "Wrap long lines" toggle row label.
    PrefPanelCodeWrap,
    /// Visual Edit code folding toggle row label.
    PrefPanelVisualCodeFolding,
    /// Code font-size row label.
    PrefPanelCodeFontSize,
    /// Button that clears an explicit code font size back to follow-reading.
    PrefPanelCodeFontFollowReading,
    /// "Preview adaptive width" row label.
    PrefPanelPreviewAdaptiveWidth,
    /// "Sync scroll" row label.
    PrefPanelSyncScroll,
    /// "Show hidden files/folders" row label.
    PrefPanelShowHiddenFiles,
    /// "Show code files in file tree" row label.
    PrefPanelShowCodeFiles,
    /// Placeholder text in an empty non-Markdown source editor buffer.
    EditorPlaceholderSource,
    /// "Keep inline syntax hidden" row label.
    PrefPanelStableVisualInline,
    /// Edit affordance drawn beside a rendered link.
    VisualInlineEditLink,
    /// Title of the floating inline-math editor.
    VisualInlineEditFormula,
    /// Field label for an inline-math payload.
    VisualInlineFormulaLabel,
    /// Title of the floating exact-token editor.
    VisualInlineEditSource,
    /// Field label for an exact authored token.
    VisualInlineSourceLabel,
    /// "Open documents in current tab" row label.
    PrefPanelOpenInCurrentTab,
    PrefPanelSingleInstance,
    /// "Markdown auto-pair" row label.
    PrefPanelMarkdownAutoPair,
    /// Show the quick-command popup when typing `/`.
    PrefPanelSlashCommands,
    /// Toggle the automatic formatting toolbar beside selected Visual Edit text.
    PrefPanelSelectionToolbar,
    /// Optional Markdown rules for bold that begins or ends with punctuation.
    PrefPanelPunctuationAdjacentBold,
    /// "Sidebar" row label.
    PrefPanelSidebar,
    /// Outline docking side and its two choices in General preferences.
    PrefPanelOutlinePosition,
    PrefPanelOutlineLeft,
    PrefPanelOutlineRight,
    /// "Heading menu" row label.
    PrefPanelHeadingMenu,
    /// H1–H5 heading depth option.
    PrefPanelHeadingMenuThree,
    /// H1–H6 heading depth option.
    PrefPanelHeadingMenuSix,
    /// Close (×) button tooltip/aria-style label for the panel.
    PrefPanelClose,
    /// "General" tab label in the Preferences panel tab strip.
    PrefPanelTabGeneral,
    /// "Appearance" tab label in the Preferences panel tab strip.
    PrefPanelTabAppearance,
    /// "Shortcuts" tab label in the Preferences panel tab strip.
    PrefPanelTabShortcuts,
    /// "Export" tab label in the Preferences panel tab strip.
    PrefPanelTabExport,
    /// Export tab section: backend (engine) choice.
    PrefExportEngineSection,
    /// Backend choice: the built-in writers (default).
    PrefExportBackendBuiltin,
    /// Backend choice: the pandoc engine.
    PrefExportBackendPandoc,
    /// Availability line while the pandoc probe runs.
    PrefExportPandocProbing,
    /// Availability line when pandoc was detected.
    PrefExportPandocFound,
    /// Availability line when pandoc was not found.
    PrefExportPandocMissing,
    /// Export tab section: pandoc-only options.
    PrefExportPandocSection,
    /// Pandoc binary path row label.
    PrefExportPandocPath,
    /// Pandoc path value when unset (system PATH lookup).
    PrefExportPandocPathAuto,
    /// Word reference template row label.
    PrefExportReferenceDoc,
    /// Reference template value when unset (bundled template).
    PrefExportReferenceDocBundled,
    /// Path row action: open the native file picker.
    PrefExportBrowseAction,
    /// Path row action: restore the default value.
    PrefExportResetAction,
    /// Pandoc PDF engine row label.
    PrefExportPdfEngine,
    /// Export tab section: Word (DOCX) options.
    PrefExportDocxSection,
    /// Word page size row label.
    PrefExportDocxPageSize,
    /// Word table-of-contents toggle (pandoc path only).
    PrefExportDocxToc,
    /// Word image policy row label.
    PrefExportDocxImages,
    /// Image policy: embed local images.
    PrefExportDocxImagesEmbed,
    /// Image policy: export local images as `alt: url` text.
    PrefExportDocxImagesText,
    /// Export tab section: PDF options.
    PrefExportPdfSection,
    /// PDF page size row label.
    PrefExportPdfPageSize,
    /// PDF page margin row label (millimetres).
    PrefExportPdfMargin,
    /// PDF table-of-contents toggle.
    PrefExportPdfToc,
    /// PDF page-number footer toggle.
    PrefExportPdfPageNumbers,
    /// File picker title for the pandoc binary.
    PrefExportPickPandocTitle,
    /// File picker title for the Word reference template.
    PrefExportPickReferenceTitle,
    /// File picker filter label for Word documents.
    PrefExportPickReferenceFilter,
    /// Prompt shown in a shortcut row while it waits for a key press.
    ShortcutCapturePrompt,
    /// Inline feedback for a keystroke that may not be assigned at all.
    ShortcutErrorNotAssignable,
    /// Inline feedback for a keystroke already in use. {0}=conflicting target.
    ShortcutErrorConflict,
    /// Per-action "restore default binding" control label.
    ShortcutResetAction,
    /// Status line after a shortcut was reassigned. {0}=new binding label.
    StatusShortcutUpdated,
    /// Status line after a shortcut was restored to its default.
    StatusShortcutReset,

    // --- Diagram preview ---
    DiagramLoading,
    DiagramZoomHint,
    DiagramUnsupported,
    DiagramInputTooLarge,
    DiagramInvalidSource,
    DiagramUnsafeOutput,
    DiagramRenderFailed,

    // --- Math preview ---
    MathRendering,
    MathInvalid,
    MathTooLarge,
    MathUnsupported,
    MathRenderFailed,
    /// Hover control that expands the LaTeX / diagram source pane in Visual Edit.
    EditSource,

    /// "Modified" save-state token in the title bar.
    TitleModified,
    /// "Saved" save-state token in the title bar.
    TitleSaved,
    StatusSavedLocally,

    // --- Client-side window controls (Linux client-side decorations) ---
    /// Window-control tooltip: minimize the window.
    TooltipMinimizeWindow,
    /// Window-control tooltip: maximize the window.
    TooltipMaximizeWindow,
    /// Window-control tooltip: restore the window from maximized.
    TooltipRestoreWindow,
    /// Window-control tooltip: close the window.
    TooltipCloseWindow,
}

/// P0 document-resource/link/conflict workflow strings. Kept as a compact
/// table so this cross-cutting workflow cannot accidentally ship an English
/// literal in one of the seven supported interfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum P0Msg {
    SaveBeforeImage,
    ImagePartialFailure,
    ChooseReplacementImage,
    UnsupportedImage,
    ImageSourceAmbiguous,
    ImageReplaceFailed,
    DroppedImageReadFailed,
    ExternalReloaded,
    ExternalConflict,
    ExternalMissing,
    ExternalDialogTitle,
    ExternalDialogDetail,
    Reload,
    Overwrite,
    SaveCopy,
    WaitingExternalDecision,
    ExternalOverwritten,
    ExternalReloadDiscarded,
    EditingLink,
    LinkUrlRequired,
    LinkStale,
    EditLink,
    LinkText,
    LinkUrl,
    OptionalTitle,
    Apply,
    Left,
    Center,
    Right,
    Replace,
    MissingImage,
    IntegrityMutationRejected,
}

const P0_EN: [&str; 32] = [
    "Save the Markdown document before adding image resources",
    "Images inserted; some resources failed: {0}",
    "Choose replacement image",
    "Unsupported image format",
    "The image source is not exact enough to replace safely",
    "Could not replace image: {0}",
    "Could not read dropped image: {0}",
    "Reloaded an external file change",
    "The file changed outside Markion; choose Reload, Overwrite, or Save a Copy",
    "The file was removed outside Markion; local edits are preserved",
    "File changed outside Markion",
    "{0}\n\nReload the disk version, overwrite it with your local edits, or save your edits to another file.",
    "Reload",
    "Overwrite",
    "Save a Copy",
    "Waiting for an external-change decision",
    "External file overwritten with local edits",
    "Reloaded the external file; local unsaved edits were discarded",
    "Editing link URL and title",
    "A link URL is required",
    "The document changed while the link editor was open; no link was written",
    "Edit link",
    "Text",
    "URL",
    "Title (optional)",
    "Apply",
    "Left",
    "Center",
    "Right",
    "Replace…",
    "Image unavailable. Check the path or connection.",
    "An unsafe or stale edit was rejected; the document was preserved. Details were written to the Markion log.",
];

const P0_KO: [&str; 32] = [
    "이미지 리소스를 추가하기 전에 Markdown 문서를 저장하세요",
    "이미지를 삽입했습니다. 일부 리소스 처리 실패: {0}",
    "교체할 이미지 선택",
    "지원하지 않는 이미지 형식",
    "이미지 소스를 안전하게 교체할 만큼 정확히 식별할 수 없습니다",
    "이미지를 교체할 수 없습니다: {0}",
    "끌어놓은 이미지를 읽을 수 없습니다: {0}",
    "외부에서 변경된 파일을 다시 불러왔습니다",
    "파일이 Markion 외부에서 변경되었습니다. 다시 불러오기, 덮어쓰기 또는 복사본 저장을 선택하세요",
    "파일이 Markion 외부에서 삭제되었습니다. 로컬 편집 내용은 보존됩니다",
    "파일이 Markion 외부에서 변경됨",
    "{0}\n\n디스크 버전을 다시 불러오거나 로컬 편집 내용으로 덮어쓰거나 편집 내용을 다른 파일로 저장하세요.",
    "다시 불러오기",
    "덮어쓰기",
    "복사본 저장",
    "외부 변경 처리 선택 대기 중",
    "외부 파일을 로컬 편집 내용으로 덮어썼습니다",
    "외부 파일을 다시 불러왔습니다. 저장하지 않은 로컬 편집 내용은 버렸습니다",
    "링크 URL 및 제목 편집 중",
    "링크 URL이 필요합니다",
    "링크 편집기가 열린 동안 문서가 변경되어 링크를 저장하지 않았습니다",
    "링크 편집",
    "텍스트",
    "URL",
    "제목 (선택 사항)",
    "적용",
    "왼쪽",
    "가운데",
    "오른쪽",
    "교체…",
    "이미지를 사용할 수 없습니다. 경로나 연결을 확인하세요.",
    "안전하지 않거나 오래된 편집을 거부하고 문서를 보존했습니다. 세부 정보는 Markion 로그에 기록했습니다.",
];
const P0_ZH_HANS: [&str; 32] = [
    "添加图片资源前请先保存 Markdown 文档",
    "图片已插入；部分资源失败：{0}",
    "选择替换图片",
    "不支持的图片格式",
    "图片源码不够精确，无法安全替换",
    "无法替换图片：{0}",
    "无法读取拖入的图片：{0}",
    "已重新加载外部文件更改",
    "文件已在 Markion 外部更改；请选择重新加载、覆盖或另存副本",
    "文件已在 Markion 外部删除；本地编辑已保留",
    "文件已在 Markion 外部更改",
    "{0}\n\n可重新加载磁盘版本、用本地编辑覆盖，或将编辑另存为其他文件。",
    "重新加载",
    "覆盖",
    "另存副本",
    "正在等待外部更改处理",
    "已用本地编辑覆盖外部文件",
    "已重新加载外部文件；本地未保存编辑已丢弃",
    "编辑链接 URL 和标题",
    "必须填写链接 URL",
    "链接编辑器打开期间文档已更改；未写入链接",
    "编辑链接",
    "文本",
    "URL",
    "标题（可选）",
    "应用",
    "左对齐",
    "居中",
    "右对齐",
    "替换…",
    "图片无法加载，请检查路径或网络连接。",
    "已拒绝不安全或过期的编辑，文档内容已保留；详情已写入 Markion 日志。",
];
const P0_ZH_HANT: [&str; 32] = [
    "加入圖片資源前請先儲存 Markdown 文件",
    "圖片已插入；部分資源失敗：{0}",
    "選擇替換圖片",
    "不支援的圖片格式",
    "圖片原始碼不夠精確，無法安全替換",
    "無法替換圖片：{0}",
    "無法讀取拖入的圖片：{0}",
    "已重新載入外部檔案變更",
    "檔案已在 Markion 外部變更；請選擇重新載入、覆寫或另存副本",
    "檔案已在 Markion 外部刪除；本機編輯已保留",
    "檔案已在 Markion 外部變更",
    "{0}\n\n可重新載入磁碟版本、以本機編輯覆寫，或將編輯另存為其他檔案。",
    "重新載入",
    "覆寫",
    "另存副本",
    "正在等待外部變更處理",
    "已用本機編輯覆寫外部檔案",
    "已重新載入外部檔案；本機未儲存編輯已捨棄",
    "編輯連結 URL 和標題",
    "必須填寫連結 URL",
    "連結編輯器開啟期間文件已變更；未寫入連結",
    "編輯連結",
    "文字",
    "URL",
    "標題（可選）",
    "套用",
    "靠左",
    "置中",
    "靠右",
    "替換…",
    "圖片無法載入，請檢查路徑或網路連線。",
    "已拒絕不安全或過期的編輯，文件內容已保留；詳情已寫入 Markion 日誌。",
];
const P0_JA: [&str; 32] = [
    "画像リソースを追加する前に Markdown 文書を保存してください",
    "画像を挿入しました。一部のリソースに失敗しました: {0}",
    "置換画像を選択",
    "未対応の画像形式です",
    "画像ソースを安全に置換できる正確な範囲がありません",
    "画像を置換できません: {0}",
    "ドロップした画像を読み込めません: {0}",
    "外部ファイルの変更を再読み込みしました",
    "ファイルが Markion 外で変更されました。再読み込み、上書き、コピーを保存から選択してください",
    "ファイルが Markion 外で削除されました。ローカル編集は保持されています",
    "ファイルが Markion 外で変更されました",
    "{0}\n\nディスク版を再読み込みするか、ローカル編集で上書きするか、別のファイルに保存してください。",
    "再読み込み",
    "上書き",
    "コピーを保存",
    "外部変更の選択を待っています",
    "ローカル編集で外部ファイルを上書きしました",
    "外部ファイルを再読み込みし、未保存のローカル編集を破棄しました",
    "リンクの URL とタイトルを編集",
    "リンク URL が必要です",
    "リンク編集中に文書が変更されたため、リンクは書き込まれませんでした",
    "リンクを編集",
    "テキスト",
    "URL",
    "タイトル（任意）",
    "適用",
    "左",
    "中央",
    "右",
    "置換…",
    "画像を読み込めません。パスや接続を確認してください。",
    "安全でないか古い編集を拒否し、文書を保持しました。詳細は Markion ログに記録されています。",
];
const P0_FR: [&str; 32] = [
    "Enregistrez le document Markdown avant d’ajouter des images",
    "Images insérées ; certains fichiers ont échoué : {0}",
    "Choisir l’image de remplacement",
    "Format d’image non pris en charge",
    "La source de l’image n’est pas assez précise pour être remplacée",
    "Impossible de remplacer l’image : {0}",
    "Impossible de lire l’image déposée : {0}",
    "Modification externe rechargée",
    "Le fichier a changé hors de Markion ; choisissez Recharger, Écraser ou Enregistrer une copie",
    "Le fichier a été supprimé hors de Markion ; les modifications locales sont conservées",
    "Fichier modifié hors de Markion",
    "{0}\n\nRechargez la version disque, écrasez-la avec vos modifications ou enregistrez une copie.",
    "Recharger",
    "Écraser",
    "Enregistrer une copie",
    "En attente d’une décision sur la modification externe",
    "Fichier externe écrasé avec les modifications locales",
    "Fichier externe rechargé ; modifications locales non enregistrées abandonnées",
    "Modifier l’URL et le titre du lien",
    "Une URL est requise",
    "Le document a changé pendant l’édition ; aucun lien n’a été écrit",
    "Modifier le lien",
    "Texte",
    "URL",
    "Titre (facultatif)",
    "Appliquer",
    "Gauche",
    "Centre",
    "Droite",
    "Remplacer…",
    "Image indisponible. Vérifiez le chemin ou la connexion.",
    "Une modification non sûre ou obsolète a été refusée ; le document a été préservé. Les détails figurent dans le journal Markion.",
];
const P0_DE: [&str; 32] = [
    "Speichern Sie das Markdown-Dokument, bevor Sie Bilder hinzufügen",
    "Bilder eingefügt; einige Ressourcen sind fehlgeschlagen: {0}",
    "Ersatzbild auswählen",
    "Nicht unterstütztes Bildformat",
    "Die Bildquelle ist für einen sicheren Austausch nicht eindeutig genug",
    "Bild konnte nicht ersetzt werden: {0}",
    "Abgelegtes Bild konnte nicht gelesen werden: {0}",
    "Externe Dateiänderung neu geladen",
    "Die Datei wurde außerhalb von Markion geändert; wählen Sie Neu laden, Überschreiben oder Kopie speichern",
    "Die Datei wurde außerhalb von Markion gelöscht; lokale Änderungen bleiben erhalten",
    "Datei außerhalb von Markion geändert",
    "{0}\n\nLaden Sie die Festplattenversion neu, überschreiben Sie sie mit lokalen Änderungen oder speichern Sie eine Kopie.",
    "Neu laden",
    "Überschreiben",
    "Kopie speichern",
    "Warte auf Entscheidung zur externen Änderung",
    "Externe Datei mit lokalen Änderungen überschrieben",
    "Externe Datei neu geladen; ungespeicherte lokale Änderungen verworfen",
    "Link-URL und Titel bearbeiten",
    "Eine Link-URL ist erforderlich",
    "Das Dokument wurde während der Linkbearbeitung geändert; kein Link wurde geschrieben",
    "Link bearbeiten",
    "Text",
    "URL",
    "Titel (optional)",
    "Anwenden",
    "Links",
    "Mitte",
    "Rechts",
    "Ersetzen…",
    "Bild nicht verfügbar. Pfad oder Verbindung prüfen.",
    "Eine unsichere oder veraltete Bearbeitung wurde abgelehnt; das Dokument blieb erhalten. Details stehen im Markion-Protokoll.",
];
const P0_ES: [&str; 32] = [
    "Guarda el documento Markdown antes de añadir imágenes",
    "Imágenes insertadas; algunos recursos fallaron: {0}",
    "Elegir imagen de reemplazo",
    "Formato de imagen no compatible",
    "La fuente de la imagen no es lo bastante exacta para reemplazarla con seguridad",
    "No se pudo reemplazar la imagen: {0}",
    "No se pudo leer la imagen arrastrada: {0}",
    "Cambio externo recargado",
    "El archivo cambió fuera de Markion; elige Recargar, Sobrescribir o Guardar una copia",
    "El archivo se eliminó fuera de Markion; las ediciones locales se conservaron",
    "Archivo modificado fuera de Markion",
    "{0}\n\nRecarga la versión del disco, sobrescríbela con tus ediciones o guarda una copia.",
    "Recargar",
    "Sobrescribir",
    "Guardar una copia",
    "Esperando una decisión sobre el cambio externo",
    "Archivo externo sobrescrito con ediciones locales",
    "Archivo externo recargado; se descartaron las ediciones locales sin guardar",
    "Editar URL y título del enlace",
    "Se requiere una URL",
    "El documento cambió mientras se editaba el enlace; no se escribió ningún enlace",
    "Editar enlace",
    "Texto",
    "URL",
    "Título (opcional)",
    "Aplicar",
    "Izquierda",
    "Centro",
    "Derecha",
    "Reemplazar…",
    "Imagen no disponible. Revisa la ruta o la conexión.",
    "Se rechazó una edición insegura u obsoleta; el documento se conservó. Los detalles se escribieron en el registro de Markion.",
];

pub fn p0_t(lang: Language, msg: P0Msg) -> &'static str {
    let table = match lang {
        Language::Ko => &P0_KO,
        Language::En => &P0_EN,
        Language::ZhHans => &P0_ZH_HANS,
        Language::ZhHant => &P0_ZH_HANT,
        Language::Ja => &P0_JA,
        Language::Fr => &P0_FR,
        Language::De => &P0_DE,
        Language::Es => &P0_ES,
    };
    table[msg as usize]
}

pub fn p0_tf(lang: Language, msg: P0Msg, args: &[&str]) -> String {
    let mut rendered = p0_t(lang, msg).to_string();
    for (index, value) in args.iter().enumerate() {
        rendered = rendered.replace(&format!("{{{index}}}"), value);
    }
    rendered
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum P1Msg {
    RecoveryManagerTitle,
    RecoveryManagerDetail,
    RestoreAll,
    DiscardAll,
    RecoveryUntitled,
    RecoveryUnchanged,
    RecoveryModified,
    RecoveryMissing,
    RecoveryUnknown,
    RecoveryUnreadable,
    KeepForLater,
    RecoveryRestored,
    RecoveryDiscarded,
    RecoverySomeFailed,
    SlashCommands,
    NoCommands,
    TextBlock,
    Heading,
    BulletedList,
    NumberedList,
    TaskList,
    Quote,
    CodeBlock,
    Divider,
    Table,
    TurnInto,
    DuplicateBlock,
    DeleteBlock,
    MoveUp,
    MoveDown,
    BlockStale,
    BlockUnsupported,
    BlockMoved,
    BlockDuplicated,
    BlockDeleted,
    DragBlock,
    Close,
    TextAndHeadings,
    Lists,
    EmojiShortcodes,
    NoEmojiMatches,
}

const P1_EN: [&str; 41] = [
    "Recover documents",
    "Choose which recovery snapshots to restore or discard. Unselected snapshots stay safe on disk.",
    "Restore All",
    "Discard All",
    "Untitled document",
    "Source unchanged",
    "Source changed on disk",
    "Source file missing",
    "Source state unknown",
    "Unreadable recovery: {0}",
    "Keep for Later",
    "Recovered document: {0}",
    "Discarded recovery: {0}",
    "Some recovery snapshots could not be restored: {0}",
    "Block commands",
    "No matching commands",
    "Text",
    "Heading {0}",
    "Bulleted List",
    "Numbered List",
    "Task List",
    "Quote",
    "Code Block",
    "Divider",
    "Table",
    "Turn Into",
    "Duplicate",
    "Delete",
    "Move Up",
    "Move Down",
    "The block changed before the command was applied",
    "This command is unavailable for the current block. You can edit the Markdown source.",
    "Block moved",
    "Block duplicated",
    "Block deleted",
    "Drag block",
    "Close",
    "Text and Headings",
    "Lists",
    "Emoji",
    "No matching emoji",
];

const P1_KO: [&str; 41] = [
    "문서 복구",
    "복원하거나 버릴 복구 사본을 선택하세요. 선택하지 않은 사본은 디스크에 안전하게 보관됩니다.",
    "모두 복원",
    "모두 버리기",
    "제목 없는 문서",
    "원본 변경 없음",
    "디스크의 원본 변경됨",
    "원본 파일 없음",
    "원본 상태 알 수 없음",
    "읽을 수 없는 복구 사본: {0}",
    "나중을 위해 보관",
    "문서 복구됨: {0}",
    "복구 사본 버림: {0}",
    "일부 복구 사본을 복원하지 못했습니다: {0}",
    "블록 명령",
    "일치하는 명령 없음",
    "텍스트",
    "제목 {0}",
    "글머리 기호 목록",
    "번호 목록",
    "할 일 목록",
    "인용",
    "코드 블록",
    "구분선",
    "표",
    "다음으로 변환",
    "복제",
    "삭제",
    "위로 이동",
    "아래로 이동",
    "명령을 적용하기 전에 블록이 변경되었습니다",
    "현재 블록에는 이 명령을 적용할 수 없습니다. Markdown 원본을 편집할 수 있습니다.",
    "블록 이동됨",
    "블록 복제됨",
    "블록 삭제됨",
    "블록 끌기",
    "닫기",
    "텍스트 및 제목",
    "목록",
    "이모지",
    "일치하는 이모지 없음",
];
const P1_ZH_HANS: [&str; 41] = [
    "恢复文档",
    "选择要恢复或放弃的恢复快照。未选择的快照会安全保留在磁盘上。",
    "全部恢复",
    "全部放弃",
    "未命名文档",
    "源文件未更改",
    "源文件已在磁盘上更改",
    "源文件缺失",
    "源文件状态未知",
    "恢复文件无法读取：{0}",
    "稍后处理",
    "已恢复文档：{0}",
    "已放弃恢复：{0}",
    "部分恢复快照无法恢复：{0}",
    "块命令",
    "没有匹配的命令",
    "文本",
    "标题 {0}",
    "项目符号列表",
    "编号列表",
    "任务列表",
    "引用",
    "代码块",
    "分隔线",
    "表格",
    "转换为",
    "复制块",
    "删除块",
    "上移",
    "下移",
    "应用命令前块已更改",
    "此命令不适用于当前块。可在源码模式中编辑。",
    "块已移动",
    "块已复制",
    "块已删除",
    "拖动块",
    "关闭",
    "文本与标题",
    "列表",
    "表情符号",
    "没有匹配的表情",
];
const P1_ZH_HANT: [&str; 41] = [
    "復原文件",
    "選擇要復原或捨棄的復原快照。未選取的快照會安全保留在磁碟上。",
    "全部復原",
    "全部捨棄",
    "未命名文件",
    "來源檔案未變更",
    "來源檔案已在磁碟上變更",
    "來源檔案遺失",
    "來源檔案狀態未知",
    "復原檔案無法讀取：{0}",
    "稍後處理",
    "已復原文件：{0}",
    "已捨棄復原：{0}",
    "部分復原快照無法復原：{0}",
    "區塊命令",
    "沒有相符的命令",
    "文字",
    "標題 {0}",
    "項目符號清單",
    "編號清單",
    "工作清單",
    "引用",
    "程式碼區塊",
    "分隔線",
    "表格",
    "轉換為",
    "複製區塊",
    "刪除區塊",
    "上移",
    "下移",
    "套用命令前區塊已變更",
    "此命令不適用於目前的區塊。可在原始碼模式中編輯。",
    "區塊已移動",
    "區塊已複製",
    "區塊已刪除",
    "拖動區塊",
    "關閉",
    "文字與標題",
    "清單",
    "表情符號",
    "沒有符合的表情",
];
const P1_JA: [&str; 41] = [
    "文書を復元",
    "復元または破棄するスナップショットを選択します。未選択のものはディスクに保持されます。",
    "すべて復元",
    "すべて破棄",
    "無題の文書",
    "元ファイルは未変更",
    "元ファイルはディスク上で変更済み",
    "元ファイルがありません",
    "元ファイルの状態は不明",
    "復元ファイルを読めません: {0}",
    "後で処理",
    "文書を復元しました: {0}",
    "復元を破棄しました: {0}",
    "一部の復元に失敗しました: {0}",
    "ブロックコマンド",
    "一致するコマンドはありません",
    "テキスト",
    "見出し {0}",
    "箇条書き",
    "番号付きリスト",
    "タスクリスト",
    "引用",
    "コードブロック",
    "区切り線",
    "表",
    "変換",
    "複製",
    "削除",
    "上へ移動",
    "下へ移動",
    "コマンド適用前にブロックが変更されました",
    "このブロックではこのコマンドを使えません。Markdown ソースを編集できます。",
    "ブロックを移動しました",
    "ブロックを複製しました",
    "ブロックを削除しました",
    "ブロックをドラッグ",
    "閉じる",
    "テキストと見出し",
    "リスト",
    "絵文字",
    "一致する絵文字はありません",
];
const P1_FR: [&str; 41] = [
    "Récupérer des documents",
    "Choisissez les instantanés à restaurer ou supprimer. Les autres restent sur le disque.",
    "Tout restaurer",
    "Tout supprimer",
    "Document sans titre",
    "Source inchangée",
    "Source modifiée sur le disque",
    "Fichier source absent",
    "État de la source inconnu",
    "Récupération illisible : {0}",
    "Conserver pour plus tard",
    "Document restauré : {0}",
    "Récupération supprimée : {0}",
    "Certains instantanés n’ont pas pu être restaurés : {0}",
    "Commandes de bloc",
    "Aucune commande correspondante",
    "Texte",
    "Titre {0}",
    "Liste à puces",
    "Liste numérotée",
    "Liste de tâches",
    "Citation",
    "Bloc de code",
    "Séparateur",
    "Tableau",
    "Transformer en",
    "Dupliquer",
    "Supprimer",
    "Monter",
    "Descendre",
    "Le bloc a changé avant l’application",
    "Cette commande est indisponible pour ce bloc. Vous pouvez modifier le Markdown source.",
    "Bloc déplacé",
    "Bloc dupliqué",
    "Bloc supprimé",
    "Faire glisser le bloc",
    "Fermer",
    "Texte et titres",
    "Listes",
    "Emoji",
    "Aucun emoji correspondant",
];
const P1_DE: [&str; 41] = [
    "Dokumente wiederherstellen",
    "Wählen Sie Wiederherstellungen aus. Nicht gewählte bleiben sicher auf dem Datenträger.",
    "Alle wiederherstellen",
    "Alle verwerfen",
    "Unbenanntes Dokument",
    "Quelldatei unverändert",
    "Quelldatei auf Datenträger geändert",
    "Quelldatei fehlt",
    "Quellstatus unbekannt",
    "Wiederherstellung nicht lesbar: {0}",
    "Später bearbeiten",
    "Dokument wiederhergestellt: {0}",
    "Wiederherstellung verworfen: {0}",
    "Einige Wiederherstellungen sind fehlgeschlagen: {0}",
    "Blockbefehle",
    "Keine passenden Befehle",
    "Text",
    "Überschrift {0}",
    "Aufzählung",
    "Nummerierte Liste",
    "Aufgabenliste",
    "Zitat",
    "Codeblock",
    "Trennlinie",
    "Tabelle",
    "Umwandeln in",
    "Duplizieren",
    "Löschen",
    "Nach oben",
    "Nach unten",
    "Der Block wurde vor der Anwendung geändert",
    "Dieser Befehl ist für den aktuellen Block nicht verfügbar. Sie können den Markdown-Quelltext bearbeiten.",
    "Block verschoben",
    "Block dupliziert",
    "Block gelöscht",
    "Block ziehen",
    "Schließen",
    "Text und Überschriften",
    "Listen",
    "Emoji",
    "Keine passenden Emoji",
];
const P1_ES: [&str; 41] = [
    "Recuperar documentos",
    "Elige qué instantáneas restaurar o descartar. Las demás permanecen seguras en el disco.",
    "Restaurar todo",
    "Descartar todo",
    "Documento sin título",
    "Fuente sin cambios",
    "Fuente modificada en el disco",
    "Falta el archivo fuente",
    "Estado de fuente desconocido",
    "Recuperación ilegible: {0}",
    "Conservar para después",
    "Documento recuperado: {0}",
    "Recuperación descartada: {0}",
    "No se pudieron restaurar algunas instantáneas: {0}",
    "Comandos de bloque",
    "No hay comandos coincidentes",
    "Texto",
    "Encabezado {0}",
    "Lista con viñetas",
    "Lista numerada",
    "Lista de tareas",
    "Cita",
    "Bloque de código",
    "Separador",
    "Tabla",
    "Convertir en",
    "Duplicar",
    "Eliminar",
    "Subir",
    "Bajar",
    "El bloque cambió antes de aplicar el comando",
    "Este comando no está disponible para el bloque actual. Puedes editar el código fuente Markdown.",
    "Bloque movido",
    "Bloque duplicado",
    "Bloque eliminado",
    "Arrastrar bloque",
    "Cerrar",
    "Texto y encabezados",
    "Listas",
    "Emoji",
    "No hay emojis coincidentes",
];

#[derive(Clone, Copy, Debug)]
pub enum BlockGripMsg {
    ShowMenu,
    AddBelow,
    CopyBlock,
    CopySelection,
    Html,
    Footnote,
    DefinitionList,
    TableOfContents,
    LinkReference,
}

pub fn block_grip_t(lang: Language, msg: BlockGripMsg) -> &'static str {
    let labels = match lang {
        Language::Ko => [
            "블록 핸들 클릭 시 메뉴 표시",
            "아래에 추가",
            "블록 복사",
            "선택 영역 복사",
            "HTML",
            "각주",
            "정의 목록",
            "목차",
            "링크 참조 정의",
        ],
        Language::En => [
            "Show block menu on grip click",
            "Add below",
            "Copy block",
            "Copy selection",
            "HTML",
            "Footnote definition",
            "Definition list",
            "Table of contents",
            "Link reference definition",
        ],
        Language::ZhHans => [
            "点击块首时显示快捷菜单",
            "在下方添加段落",
            "复制块到剪贴板",
            "复制选中内容",
            "HTML",
            "脚注定义",
            "定义列表",
            "目录",
            "链接引用定义",
        ],
        Language::ZhHant => [
            "點擊區塊開頭時顯示快捷選單",
            "在下方新增段落",
            "複製區塊至剪貼簿",
            "複製所選內容",
            "HTML",
            "註腳定義",
            "定義清單",
            "目錄",
            "連結參照定義",
        ],
        Language::Ja => [
            "ブロックのグリップをクリックしてメニューを表示",
            "下に段落を追加",
            "ブロックをコピー",
            "選択範囲をコピー",
            "HTML",
            "脚注定義",
            "定義リスト",
            "目次",
            "リンク参照定義",
        ],
        Language::Fr => [
            "Afficher le menu au clic sur la poignée du bloc",
            "Ajouter un paragraphe en dessous",
            "Copier le bloc",
            "Copier la sélection",
            "HTML",
            "Définition de note de bas de page",
            "Liste de définitions",
            "Table des matières",
            "Définition de référence de lien",
        ],
        Language::De => [
            "Blockmenü beim Klick auf den Griff anzeigen",
            "Absatz darunter einfügen",
            "Block kopieren",
            "Auswahl kopieren",
            "HTML",
            "Fußnotendefinition",
            "Definitionsliste",
            "Inhaltsverzeichnis",
            "Linkreferenzdefinition",
        ],
        Language::Es => [
            "Mostrar el menú al hacer clic en el asa del bloque",
            "Añadir párrafo debajo",
            "Copiar bloque",
            "Copiar selección",
            "HTML",
            "Definición de nota al pie",
            "Lista de definiciones",
            "Tabla de contenido",
            "Definición de referencia de enlace",
        ],
    };
    labels[match msg {
        BlockGripMsg::ShowMenu => 0,
        BlockGripMsg::AddBelow => 1,
        BlockGripMsg::CopyBlock => 2,
        BlockGripMsg::CopySelection => 3,
        BlockGripMsg::Html => 4,
        BlockGripMsg::Footnote => 5,
        BlockGripMsg::DefinitionList => 6,
        BlockGripMsg::TableOfContents => 7,
        BlockGripMsg::LinkReference => 8,
    }]
}

pub fn p1_t(lang: Language, msg: P1Msg) -> &'static str {
    let table = match lang {
        Language::Ko => &P1_KO,
        Language::En => &P1_EN,
        Language::ZhHans => &P1_ZH_HANS,
        Language::ZhHant => &P1_ZH_HANT,
        Language::Ja => &P1_JA,
        Language::Fr => &P1_FR,
        Language::De => &P1_DE,
        Language::Es => &P1_ES,
    };
    table[msg as usize]
}

pub fn p1_tf(lang: Language, msg: P1Msg, args: &[&str]) -> String {
    substitute(p1_t(lang, msg), args)
}

#[derive(Clone, Copy)]
pub enum AdvancedMsg {
    FoldCode,
    ExpandCode,
    CodeLines,
}

pub fn advanced_t(lang: Language, msg: AdvancedMsg) -> &'static str {
    let labels = match lang {
        Language::Ko => ["코드 접기", "코드 펼치기", "{0}줄"],
        Language::En => ["Fold code", "Expand code", "{0} lines"],
        Language::ZhHans => ["折叠代码", "展开代码", "{0} 行"],
        Language::ZhHant => ["摺疊程式碼", "展開程式碼", "{0} 行"],
        Language::Ja => ["コードを折りたたむ", "コードを展開", "{0} 行"],
        Language::Fr => ["Replier le code", "Déplier le code", "{0} lignes"],
        Language::De => ["Code einklappen", "Code ausklappen", "{0} Zeilen"],
        Language::Es => ["Plegar código", "Desplegar código", "{0} líneas"],
    };
    labels[match msg {
        AdvancedMsg::FoldCode => 0,
        AdvancedMsg::ExpandCode => 1,
        AdvancedMsg::CodeLines => 2,
    }]
}

/// Look up a static (non-parameterised) message for `lang`.
pub fn t(lang: Language, msg: Msg) -> &'static str {
    match lang {
        Language::Ko => ko::t(msg),
        Language::En => en(msg),
        Language::ZhHans => zh(msg),
        Language::ZhHant => zh_hant(msg),
        Language::Ja => ja(msg),
        Language::Fr => fr(msg),
        Language::De => de(msg),
        Language::Es => es(msg),
    }
}

/// Look up a templated message and substitute positional `{0}`/`{1}`/...
/// placeholders with `args`. Unknown placeholders are left verbatim.
pub fn tf(lang: Language, msg: Msg, args: &[&str]) -> String {
    let template: &str = t(lang, msg);
    substitute(template, args)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordLabel {
    Standard,
    Report,
    Compact,
    Typography,
    Font,
    FontSize,
    Line,
    Before,
    After,
    Indent,
    Cover,
    Template,
    Auto,
    Title,
    Subtitle,
    Details,
    CoverQuote,
    Navigation,
    Contents,
    Depth,
    PageNumbers,
    RunningTitle,
    Chapter,
    Landscape,
    Captions,
    Equations,
    Tables,
    HeaderFill,
    Repeat,
    Banded,
    PadX,
    PadY,
    Layout,
    Error,
    Note,
    Warning,
    Tip,
    Important,
    Caution,
    Figure,
    Table,
}

impl WordLabel {
    pub fn text(self, language: Language) -> &'static str {
        let index = match language {
            Language::En => 0,
            Language::ZhHans => 1,
            Language::ZhHant => 2,
            Language::Ja => 3,
            Language::Fr => 4,
            Language::De => 5,
            Language::Es => 6,
            Language::Ko => 7,
        };
        #[rustfmt::skip]
        let values = match self {
            Self::Standard => ["Standard","标准文档","標準文件","標準","Standard","Standard","Estándar","표준"],
            Self::Report => ["Report","专业报告","專業報告","レポート","Rapport","Bericht","Informe","보고서"],
            Self::Compact => ["Compact","紧凑文档","精簡文件","コンパクト","Compact","Kompakt","Compacto","간결"],
            Self::Typography => ["Body text","正文排版","內文排版","本文","Corps","Text","Texto","본문"],
            Self::Font => ["Body font","正文字体","內文字型","本文のフォント","Police","Schrift","Fuente","글꼴"],
            Self::FontSize => ["Font size","字号","字級","文字サイズ","Taille","Schriftgröße","Tamaño","크기"],
            Self::Line => ["Line spacing","行距","行距","行間","Interligne","Zeilenabstand","Interlineado","줄 간격"],
            Self::Before => ["Space before","段前间距","段前間距","段落前","Avant","Abstand davor","Antes","단락 앞"],
            Self::After => ["Space after","段后间距","段後間距","段落後","Après","Abstand danach","Después","단락 뒤"],
            Self::Indent => ["Indent first line","首行缩进两字符","首行縮排兩字元","字下げ","Retrait initial","Erstzeileneinzug","Sangría inicial","첫 줄 들여쓰기"],
            Self::Cover => ["Separate cover","独立封面","獨立封面","表紙","Couverture","Deckblatt","Portada","표지"],
            Self::Template => ["Cover artwork (DOCX, PNG, JPG)","封面背景（DOCX、PNG、JPG）","封面背景（DOCX、PNG、JPG）","表紙の背景","Fond de couverture","Titelbild","Fondo de portada","표지 배경"],
            Self::Auto => ["Automatic","自动","自動","自動","Auto","Automatisch","Automático","자동"],
            Self::Title => ["Cover title","封面标题","封面標題","タイトル","Titre","Titel","Título","제목"],
            Self::Subtitle => ["Subtitle","副标题","副標題","副題","Sous-titre","Untertitel","Subtítulo","부제"],
            Self::Details => ["Author, version or date","作者、版本或日期","作者、版本或日期","著者・版・日付","Auteur, version ou date","Autor, Version oder Datum","Autor, versión o fecha","저자, 버전, 날짜"],
            Self::CoverQuote => ["Move opening quote onto plain cover","纯色封面使用开篇引用","純色封面使用開頭引文","表紙に引用","Citation sur couverture simple","Zitat auf Deckblatt","Cita en portada simple","표지에 첫 인용"],
            Self::Navigation => ["Pages and navigation","页面与导航","頁面與導覽","ページと目次","Pages et navigation","Seiten und Navigation","Páginas y navegación","페이지 및 탐색"],
            Self::Contents => ["Contents","目录","目錄","目次","Sommaire","Inhaltsverzeichnis","Índice","목차"],
            Self::Depth => ["Contents levels","目录层级","目錄層級","目次の深さ","Niveaux","Ebenen","Niveles","목차 수준"],
            Self::PageNumbers => ["Page numbers","页脚页码","頁尾頁碼","ページ番号","Pagination","Seitenzahlen","Numeración","쪽 번호"],
            Self::RunningTitle => ["Document title in header","页眉显示文档标题","頁首顯示文件標題","ヘッダーに表題","Titre en en-tête","Titel in Kopfzeile","Título en encabezado","머리글 제목"],
            Self::Chapter => ["Start chapters on new pages","一级章节另起一页","章節另起新頁","章ごとに改ページ","Nouvelle page par chapitre","Kapitel auf neuer Seite","Capítulos en página nueva","장마다 새 페이지"],
            Self::Landscape => ["Landscape pages for large diagrams","大型图表自动横向分页","大型圖表自動橫向分頁","大きい図を横向き","Grands schémas en paysage","Große Grafiken quer","Diagramas grandes en horizontal","큰 도표 가로 방향"],
            Self::Captions => ["Number figures and tables","图表题注与编号","圖表標號","図表番号","Légendes numérotées","Abbildungen und Tabellen nummerieren","Numerar figuras y tablas","그림과 표 번호"],
            Self::Equations => ["Number display equations","独立公式编号","獨立公式編號","数式番号","Numéroter les équations","Formelnummern","Numerar ecuaciones","수식 번호"],
            Self::Tables => ["Tables","表格","表格","表","Tableaux","Tabellen","Tablas","표"],
            Self::HeaderFill => ["Highlight header row","突出表头","強調表頭","見出し色","En-tête coloré","Kopfzeile hervorheben","Resaltar encabezado","머리글 강조"],
            Self::Repeat => ["Repeat header on new pages","跨页重复表头","跨頁重複表頭","見出しを繰り返す","Répéter l’en-tête","Kopfzeile wiederholen","Repetir encabezado","머리글 반복"],
            Self::Banded => ["Alternate row colors","隔行底色","隔列底色","交互の行色","Lignes alternées","Zeilen abwechselnd färben","Filas alternas","교차 행 색"],
            Self::PadX => ["Left and right padding","单元格左右边距","儲存格左右邊距","左右の余白","Marges latérales","Rand links und rechts","Margen horizontal","좌우 여백"],
            Self::PadY => ["Top and bottom padding","单元格上下边距","儲存格上下邊距","上下の余白","Marges verticales","Rand oben und unten","Margen vertical","상하 여백"],
            Self::Layout => ["Word layout","Word 排版","Word 排版","Word レイアウト","Mise en page Word","Word-Layout","Diseño de Word","Word 레이아웃"],
            Self::Error => ["Select a PNG, JPEG or DOCX containing a full-page cover image.","请选择 PNG、JPEG 或包含整页封面图的 DOCX。","請選擇 PNG、JPEG 或包含整頁封面圖的 DOCX。","表紙画像が必要です","Image de couverture requise","Titelbild fehlt","Se requiere una imagen de portada","표지 이미지가 필요합니다"],
            Self::Note => ["Note","说明","說明","注記","Note","Hinweis","Nota","참고"],
            Self::Warning => ["Warning","警示","警示","警告","Avertissement","Warnung","Aviso","경고"],
            Self::Tip => ["Tip","提示","提示","ヒント","Conseil","Tipp","Consejo","팁"],
            Self::Important => ["Important","重要","重要","重要","Important","Wichtig","Importante","중요"],
            Self::Caution => ["Caution","风险","風險","注意","Attention","Vorsicht","Precaución","주의"],
            Self::Figure => ["Figure","图","圖","図","Figure","Abbildung","Figura","그림"],
            Self::Table => ["Table","表","表","表","Tableau","Tabelle","Tabla","표"],
        };
        values[index]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutPlatform {
    WindowsLinux,
    MacOS,
}

impl ShortcutPlatform {
    pub const ALL: [Self; 2] = [Self::WindowsLinux, Self::MacOS];

    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOS
        } else {
            Self::WindowsLinux
        }
    }

    pub const fn label(self, _lang: Language) -> &'static str {
        match self {
            Self::WindowsLinux => "Windows/Linux",
            Self::MacOS => "macOS",
        }
    }
}

impl Default for ShortcutPlatform {
    fn default() -> Self {
        Self::current()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShortcutCategory {
    #[default]
    Files,
    Tabs,
    Editing,
    View,
    Search,
    Tables,
    Export,
}

impl ShortcutCategory {
    pub const ALL: [Self; 7] = [
        Self::Files,
        Self::Tabs,
        Self::Editing,
        Self::View,
        Self::Search,
        Self::Tables,
        Self::Export,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ShortcutKeys {
    windows_linux: &'static [&'static str],
    macos: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutAction {
    pub label: &'static str,
    /// Stable action ids of this row, parallel to `combinations`. A row can
    /// cover several actions (e.g. "Undo/Redo"), and the i-th id owns the
    /// i-th displayed combination.
    ids: &'static [&'static str],
    windows_linux: &'static [&'static str],
    macos: &'static [&'static str],
}

impl ShortcutAction {
    pub const fn combinations(self, platform: ShortcutPlatform) -> &'static [&'static str] {
        match platform {
            ShortcutPlatform::WindowsLinux => self.windows_linux,
            ShortcutPlatform::MacOS => self.macos,
        }
    }

    /// Stable action ids behind this row, in the same order as
    /// [`Self::combinations`].
    pub const fn ids(self) -> &'static [&'static str] {
        self.ids
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutSection {
    pub category: ShortcutCategory,
    pub label: &'static str,
    pub actions: Vec<ShortcutAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutCatalog {
    pub sections: Vec<ShortcutSection>,
}

impl ShortcutCatalog {
    pub fn section(&self, category: ShortcutCategory) -> Option<&ShortcutSection> {
        self.sections
            .iter()
            .find(|section| section.category == category)
    }

    fn section_mut(&mut self, category: ShortcutCategory) -> Option<&mut ShortcutSection> {
        self.sections
            .iter_mut()
            .find(|section| section.category == category)
    }
}

pub fn shortcut_catalog(lang: Language, heading_menu_max_level: u8) -> ShortcutCatalog {
    let extended = heading_menu_max_level >= crate::model::EXTENDED_HEADING_MENU_MAX_LEVEL;
    let mut catalog = build_shortcut_catalog(shortcut_labels(lang), extended);
    catalog
        .section_mut(ShortcutCategory::Files)
        .unwrap()
        .actions
        .extend([
            ShortcutAction {
                label: git_t(lang, GitMsg::BackupAndSync),
                ids: &["show-git-sync"],
                windows_linux: &[""],
                macos: &[""],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemGitSyncNow),
                ids: &["sync-now"],
                windows_linux: &[""],
                macos: &[""],
            },
            ShortcutAction {
                label: git_t(lang, GitMsg::Commit),
                ids: &["commit-locally"],
                windows_linux: &[""],
                macos: &[""],
            },
            ShortcutAction {
                label: git_t(lang, GitMsg::Fetch),
                ids: &["check-remote"],
                windows_linux: &[""],
                macos: &[""],
            },
            ShortcutAction {
                label: git_t(lang, GitMsg::Pull),
                ids: &["pull-updates"],
                windows_linux: &[""],
                macos: &[""],
            },
            ShortcutAction {
                label: git_t(lang, GitMsg::Push),
                ids: &["push-commits"],
                windows_linux: &[""],
                macos: &[""],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemGitResolveConflict),
                ids: &["resolve-git-conflict"],
                windows_linux: &[""],
                macos: &[""],
            },
        ]);

    // These fixed editing labels already live in the shared menu catalog, so
    // reuse them here instead of duplicating another seven-language array.
    // Stable action ids still drive binding resolution in the Preferences UI.
    let editing = catalog
        .section_mut(ShortcutCategory::Editing)
        .expect("shortcut catalog contains Editing");
    let insert_before_undo = editing.actions.len().saturating_sub(1);
    editing.actions.splice(
        insert_before_undo..insert_before_undo,
        [
            ShortcutAction {
                label: t(lang, Msg::ItemBullets),
                ids: &["unordered-list"],
                windows_linux: &["Ctrl+Shift+]"],
                macos: &["Cmd+Shift+]"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemNumbers),
                ids: &["ordered-list"],
                windows_linux: &["Ctrl+Shift+["],
                macos: &["Cmd+Shift+["],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemTask),
                ids: &["task-list"],
                windows_linux: &["Ctrl+Shift+X"],
                macos: &["Cmd+Shift+X"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemQuote),
                ids: &["block-quote"],
                windows_linux: &["Ctrl+Shift+Q"],
                macos: &["Cmd+Shift+Q"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemCodeFence),
                ids: &["code-fence"],
                windows_linux: &["Ctrl+Shift+K"],
                macos: &["Cmd+Shift+K"],
            },
            ShortcutAction {
                label: crate::code_format_t(lang, crate::CodeFormatMsg::FormatCodeBlock),
                ids: &["format-code-block"],
                windows_linux: &["Ctrl+Alt+L"],
                macos: &["Cmd+Option+L"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemCopy),
                ids: &["copy"],
                windows_linux: &["Ctrl+C"],
                macos: &["Cmd+C"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemCut),
                ids: &["cut"],
                windows_linux: &["Ctrl+X"],
                macos: &["Cmd+X"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemPaste),
                ids: &["paste"],
                windows_linux: &["Ctrl+V"],
                macos: &["Cmd+V"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemPastePlain),
                ids: &["paste-plain"],
                windows_linux: &["Ctrl+Alt+V"],
                macos: &["Cmd+Option+V"],
            },
            ShortcutAction {
                label: t(lang, Msg::ItemSelectAll),
                ids: &["select-all"],
                windows_linux: &["Ctrl+A"],
                macos: &["Cmd+A"],
            },
        ],
    );

    catalog
        .section_mut(ShortcutCategory::View)
        .expect("shortcut catalog contains View")
        .actions
        .push(ShortcutAction {
            label: t(lang, Msg::ItemMarkdownReference),
            ids: &["show-markdown-reference"],
            windows_linux: &["F1"],
            macos: &["F1"],
        });

    catalog
        .section_mut(ShortcutCategory::View)
        .expect("shortcut catalog contains View")
        .actions
        .push(ShortcutAction {
            label: t(lang, Msg::ItemKeyboardShortcuts),
            ids: &["show-shortcuts"],
            // Factory-unbound; Preferences capture can still assign a key.
            windows_linux: &[""],
            macos: &[""],
        });

    catalog
        .section_mut(ShortcutCategory::View)
        .expect("View exists")
        .actions
        .push(ShortcutAction {
            label: crate::ai_i18n::ai_t(lang, crate::ai_i18n::AiMsg::Tab),
            ids: &["toggle-ai-panel"],
            windows_linux: &["Ctrl+Shift+A"],
            macos: &["Cmd+Shift+A"],
        });
    catalog
        .section_mut(ShortcutCategory::View)
        .unwrap()
        .actions
        .push(ShortcutAction {
            label: t(lang, Msg::QuickOpen),
            ids: &["quick-open"],
            windows_linux: &["Ctrl+P"],
            macos: &["Cmd+P"],
        });
    catalog
}

/// One section of the Help → Markdown Reference overlay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownReferenceSection {
    pub title: &'static str,
    pub example: &'static str,
    pub caption: &'static str,
}

/// Localized Markdown syntax cheat sheet for the Help overlay.
pub fn markdown_reference(lang: Language) -> Vec<MarkdownReferenceSection> {
    match lang {
        Language::Ko => ko::markdown_reference(),
        Language::En => markdown_reference_en(),
        Language::ZhHans => markdown_reference_zh_hans(),
        Language::ZhHant => markdown_reference_zh_hant(),
        Language::Ja => markdown_reference_ja(),
        Language::Fr => markdown_reference_fr(),
        Language::De => markdown_reference_de(),
        Language::Es => markdown_reference_es(),
    }
}

fn markdown_reference_en() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "Headings",
            example: "# H1\n## H2\n### H3",
            caption: "Use one to six # characters for heading levels.",
        },
        MarkdownReferenceSection {
            title: "Inline formatting",
            example: "*italic* **bold** ~~strike~~ `code`\n==highlight== H~2~O x^2^",
            caption: "Emphasis, strong, strikethrough, inline code, highlight, subscript, and superscript.",
        },
        MarkdownReferenceSection {
            title: "Links and images",
            example: "[text](https://example.com)\n![alt](image.png \"title\")",
            caption: "Inline links and images with optional titles.",
        },
        MarkdownReferenceSection {
            title: "Quotes and breaks",
            example: "> quoted paragraph\n\n---",
            caption: "Block quotes and thematic breaks.",
        },
        MarkdownReferenceSection {
            title: "Lists",
            example: "- item\n  - nested\n1. ordered\n- [ ] task\n- [x] done",
            caption: "Unordered, ordered, nested, and task lists.",
        },
        MarkdownReferenceSection {
            title: "Tables",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "GFM pipe tables with optional alignment markers.",
        },
        MarkdownReferenceSection {
            title: "Code",
            example: "```rust\nfn main() {}\n```",
            caption: "Fenced code blocks with an optional language tag.",
        },
        MarkdownReferenceSection {
            title: "Math",
            example: "Inline $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "Inline and display math with TeX-style delimiters.",
        },
        MarkdownReferenceSection {
            title: "Footnotes and references",
            example: "See note.[^1]\n\n[^1]: Footnote text.\n\n[label]: https://example.com",
            caption: "Footnote markers and reference-style link definitions.",
        },
    ]
}

fn markdown_reference_zh_hans() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "标题",
            example: "# H1\n## H2\n### H3",
            caption: "用 1 到 6 个 # 表示标题级别。",
        },
        MarkdownReferenceSection {
            title: "行内格式",
            example: "*斜体* **粗体** ~~删除线~~ `代码`\n==高亮== H~2~O x^2^",
            caption: "强调、加粗、删除线、行内代码、高亮、下标与上标。",
        },
        MarkdownReferenceSection {
            title: "链接与图片",
            example: "[文本](https://example.com)\n![替代文本](image.png \"标题\")",
            caption: "行内链接与图片，标题可选。",
        },
        MarkdownReferenceSection {
            title: "引用与分隔线",
            example: "> 引用段落\n\n---",
            caption: "引用块与主题分隔线。",
        },
        MarkdownReferenceSection {
            title: "列表",
            example: "- 项目\n  - 嵌套\n1. 有序\n- [ ] 待办\n- [x] 完成",
            caption: "无序、有序、嵌套与任务列表。",
        },
        MarkdownReferenceSection {
            title: "表格",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "GFM 管道表格，可含对齐标记。",
        },
        MarkdownReferenceSection {
            title: "代码",
            example: "```rust\nfn main() {}\n```",
            caption: "围栏代码块，可指定语言。",
        },
        MarkdownReferenceSection {
            title: "数学公式",
            example: "行内 $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "行内与独立公式，使用 TeX 风格定界符。",
        },
        MarkdownReferenceSection {
            title: "脚注与引用链接",
            example: "见注释。[^1]\n\n[^1]: 脚注内容。\n\n[label]: https://example.com",
            caption: "脚注标记与参考式链接定义。",
        },
    ]
}

fn markdown_reference_zh_hant() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "標題",
            example: "# H1\n## H2\n### H3",
            caption: "用 1 到 6 個 # 表示標題層級。",
        },
        MarkdownReferenceSection {
            title: "行內格式",
            example: "*斜體* **粗體** ~~刪除線~~ `程式碼`\n==反白== H~2~O x^2^",
            caption: "強調、粗體、刪除線、行內程式碼、反白、下標與上標。",
        },
        MarkdownReferenceSection {
            title: "連結與圖片",
            example: "[文字](https://example.com)\n![替代文字](image.png \"標題\")",
            caption: "行內連結與圖片，標題可選。",
        },
        MarkdownReferenceSection {
            title: "引用與分隔線",
            example: "> 引用段落\n\n---",
            caption: "引用區塊與主題分隔線。",
        },
        MarkdownReferenceSection {
            title: "清單",
            example: "- 項目\n  - 巢狀\n1. 有序\n- [ ] 待辦\n- [x] 完成",
            caption: "無序、有序、巢狀與工作清單。",
        },
        MarkdownReferenceSection {
            title: "表格",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "GFM 管線表格，可含對齊標記。",
        },
        MarkdownReferenceSection {
            title: "程式碼",
            example: "```rust\nfn main() {}\n```",
            caption: "圍欄程式碼區塊，可指定語言。",
        },
        MarkdownReferenceSection {
            title: "數學公式",
            example: "行內 $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "行內與獨立公式，使用 TeX 風格定界符。",
        },
        MarkdownReferenceSection {
            title: "腳註與參考連結",
            example: "見註解。[^1]\n\n[^1]: 腳註內容。\n\n[label]: https://example.com",
            caption: "腳註標記與參考式連結定義。",
        },
    ]
}

fn markdown_reference_ja() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "見出し",
            example: "# H1\n## H2\n### H3",
            caption: "# を 1〜6 個付けて見出しレベルを指定します。",
        },
        MarkdownReferenceSection {
            title: "インライン書式",
            example: "*斜体* **太字** ~~取消線~~ `コード`\n==ハイライト== H~2~O x^2^",
            caption: "強調、太字、取消線、インラインコード、ハイライト、下付き、上付き。",
        },
        MarkdownReferenceSection {
            title: "リンクと画像",
            example: "[テキスト](https://example.com)\n![代替テキスト](image.png \"タイトル\")",
            caption: "インラインのリンクと画像。タイトルは任意です。",
        },
        MarkdownReferenceSection {
            title: "引用と区切り線",
            example: "> 引用段落\n\n---",
            caption: "引用ブロックと水平線。",
        },
        MarkdownReferenceSection {
            title: "リスト",
            example: "- 項目\n  - ネスト\n1. 順序付き\n- [ ] タスク\n- [x] 完了",
            caption: "箇条書き、番号付き、ネスト、タスクリスト。",
        },
        MarkdownReferenceSection {
            title: "表",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "GFM のパイプ表。配置記号も使えます。",
        },
        MarkdownReferenceSection {
            title: "コード",
            example: "```rust\nfn main() {}\n```",
            caption: "言語タグ付きのフェンスコードブロック。",
        },
        MarkdownReferenceSection {
            title: "数式",
            example: "インライン $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "インラインとディスプレイ数式（TeX 風区切り）。",
        },
        MarkdownReferenceSection {
            title: "脚注と参照リンク",
            example: "注を参照。[^1]\n\n[^1]: 脚注本文。\n\n[label]: https://example.com",
            caption: "脚注マーカーと参照形式のリンク定義。",
        },
    ]
}

fn markdown_reference_fr() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "Titres",
            example: "# H1\n## H2\n### H3",
            caption: "Utilisez un à six # pour le niveau de titre.",
        },
        MarkdownReferenceSection {
            title: "Mise en forme en ligne",
            example: "*italique* **gras** ~~barré~~ `code`\n==surligné== H~2~O x^2^",
            caption: "Emphase, gras, barré, code en ligne, surlignage, indice et exposant.",
        },
        MarkdownReferenceSection {
            title: "Liens et images",
            example: "[texte](https://example.com)\n![alt](image.png \"titre\")",
            caption: "Liens et images en ligne, titre optionnel.",
        },
        MarkdownReferenceSection {
            title: "Citations et séparateurs",
            example: "> paragraphe cité\n\n---",
            caption: "Citations et lignes thématiques.",
        },
        MarkdownReferenceSection {
            title: "Listes",
            example: "- élément\n  - imbriqué\n1. ordonnée\n- [ ] tâche\n- [x] fait",
            caption: "Listes non ordonnées, ordonnées, imbriquées et de tâches.",
        },
        MarkdownReferenceSection {
            title: "Tableaux",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "Tableaux GFM avec alignement optionnel.",
        },
        MarkdownReferenceSection {
            title: "Code",
            example: "```rust\nfn main() {}\n```",
            caption: "Blocs de code délimités, langage optionnel.",
        },
        MarkdownReferenceSection {
            title: "Mathématiques",
            example: "En ligne $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "Formules en ligne et affichées, délimiteurs style TeX.",
        },
        MarkdownReferenceSection {
            title: "Notes et références",
            example: "Voir la note.[^1]\n\n[^1]: Texte de note.\n\n[label]: https://example.com",
            caption: "Marqueurs de notes de bas de page et définitions de liens.",
        },
    ]
}

fn markdown_reference_de() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "Überschriften",
            example: "# H1\n## H2\n### H3",
            caption: "Ein bis sechs # für die Überschriftenebene.",
        },
        MarkdownReferenceSection {
            title: "Inline-Formatierung",
            example: "*kursiv* **fett** ~~durchgestrichen~~ `Code`\n==hervorgehoben== H~2~O x^2^",
            caption: "Betonung, Fett, Durchgestrichen, Inline-Code, Markierung, Index und Exponent.",
        },
        MarkdownReferenceSection {
            title: "Links und Bilder",
            example: "[Text](https://example.com)\n![Alt](image.png \"Titel\")",
            caption: "Inline-Links und Bilder mit optionalem Titel.",
        },
        MarkdownReferenceSection {
            title: "Zitate und Trenner",
            example: "> zitierter Absatz\n\n---",
            caption: "Zitatblöcke und thematische Trenner.",
        },
        MarkdownReferenceSection {
            title: "Listen",
            example: "- Eintrag\n  - verschachtelt\n1. nummeriert\n- [ ] Aufgabe\n- [x] erledigt",
            caption: "Ungeordnete, geordnete, verschachtelte und Aufgabenlisten.",
        },
        MarkdownReferenceSection {
            title: "Tabellen",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "GFM-Pipe-Tabellen mit optionaler Ausrichtung.",
        },
        MarkdownReferenceSection {
            title: "Code",
            example: "```rust\nfn main() {}\n```",
            caption: "Eingezäunte Codeblöcke mit optionaler Sprache.",
        },
        MarkdownReferenceSection {
            title: "Mathematik",
            example: "Inline $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "Inline- und Display-Mathematik mit TeX-artigen Begrenzern.",
        },
        MarkdownReferenceSection {
            title: "Fußnoten und Referenzen",
            example: "Siehe Hinweis.[^1]\n\n[^1]: Fußnotentext.\n\n[label]: https://example.com",
            caption: "Fußnotenmarker und referenzartige Linkdefinitionen.",
        },
    ]
}

fn markdown_reference_es() -> Vec<MarkdownReferenceSection> {
    vec![
        MarkdownReferenceSection {
            title: "Encabezados",
            example: "# H1\n## H2\n### H3",
            caption: "Use de uno a seis # para el nivel de encabezado.",
        },
        MarkdownReferenceSection {
            title: "Formato en línea",
            example: "*cursiva* **negrita** ~~tachado~~ `código`\n==resaltado== H~2~O x^2^",
            caption: "Énfasis, negrita, tachado, código en línea, resaltado, subíndice y superíndice.",
        },
        MarkdownReferenceSection {
            title: "Enlaces e imágenes",
            example: "[texto](https://example.com)\n![alt](image.png \"título\")",
            caption: "Enlaces e imágenes en línea, con título opcional.",
        },
        MarkdownReferenceSection {
            title: "Citas y separadores",
            example: "> párrafo citado\n\n---",
            caption: "Citas en bloque y saltos temáticos.",
        },
        MarkdownReferenceSection {
            title: "Listas",
            example: "- elemento\n  - anidado\n1. ordenada\n- [ ] tarea\n- [x] hecho",
            caption: "Listas sin orden, ordenadas, anidadas y de tareas.",
        },
        MarkdownReferenceSection {
            title: "Tablas",
            example: "| A | B |\n| --- | --- |\n| 1 | 2 |",
            caption: "Tablas GFM con alineación opcional.",
        },
        MarkdownReferenceSection {
            title: "Código",
            example: "```rust\nfn main() {}\n```",
            caption: "Bloques de código cercados, lenguaje opcional.",
        },
        MarkdownReferenceSection {
            title: "Matemáticas",
            example: "En línea $E = mc^2$\n\n$$\n\\sum_{n=1}^{10} n\n$$",
            caption: "Fórmulas en línea y en bloque con delimitadores estilo TeX.",
        },
        MarkdownReferenceSection {
            title: "Notas y referencias",
            example: "Ver nota.[^1]\n\n[^1]: Texto de nota.\n\n[label]: https://example.com",
            caption: "Marcadores de notas al pie y definiciones de enlace por referencia.",
        },
    ]
}

struct ShortcutLabels {
    sections: [&'static str; 7],
    files: [&'static str; 6],
    tabs: [&'static str; 4],
    editing: [&'static str; 8],
    view: [&'static str; 13],
    search: [&'static str; 3],
    tables: [&'static str; 4],
    export: [&'static str; 7],
}

/// Stable action ids per catalog row, parallel to the `*_KEYS` tables below.
/// These are the `config.toml` `[shortcuts]` keys, so the settings UI can map
/// a displayed combination back to the action it belongs to.
const FILE_IDS: [&[&str]; 6] = [
    &["new-document"],
    &["open-document"],
    &["open-folder"],
    &["save-document"],
    &["save-document-as"],
    &["quit"],
];

const TAB_IDS: [&[&str]; 4] = [
    &["new-tab"],
    &["open-in-new-tab"],
    &["close-tab"],
    &["next-tab", "prev-tab"],
];

const EDITING_IDS: [&[&str]; 8] = [
    &["bold"],
    &["italic"],
    &["inline-code"],
    &["insert-link"],
    &["insert-image"],
    &[
        "paragraph",
        "heading-1",
        "heading-2",
        "heading-3",
        "heading-4",
        "heading-5",
    ],
    &["undo", "redo"],
    &["redo"],
];

const EDITING_IDS_EXTENDED: [&[&str]; 8] = [
    &["bold"],
    &["italic"],
    &["inline-code"],
    &["insert-link"],
    &["insert-image"],
    &[
        "paragraph",
        "heading-1",
        "heading-2",
        "heading-3",
        "heading-4",
        "heading-5",
        "heading-6",
    ],
    &["undo", "redo"],
    &["redo"],
];

const VIEW_IDS: [&[&str]; 13] = [
    &["toggle-view-mode"],
    &["set-edit-mode"],
    &["set-visual-edit-mode"],
    &["set-read-mode"],
    &["toggle-sidebar"],
    &["toggle-file-tree"],
    &["toggle-outline"],
    &["focus-file-tree-search"],
    &["cycle-theme"],
    &["toggle-focus-mode"],
    &["toggle-typewriter-mode"],
    &["toggle-code-line-numbers"],
    &["show-preferences"],
];

const SEARCH_IDS: [&[&str]; 3] = [
    &["show-find"],
    &["show-replace"],
    &["find-next", "find-previous"],
];

const TABLE_IDS: [&[&str]; 4] = [
    &["format-table"],
    &["table-add-row", "table-delete-row"],
    &["table-move-row-up", "table-move-row-down"],
    &["table-add-column", "table-delete-column"],
];

const EXPORT_IDS: [&[&str]; 7] = [
    &["export-html"],
    &["export-plain-html"],
    &["export-pdf"],
    &["export-latex"],
    &["export-docx"],
    &["export-png"],
    &["export-jpeg"],
];

const FILE_KEYS: [ShortcutKeys; 6] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+N"],
        macos: &["Cmd+N"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+O"],
        macos: &["Cmd+O"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+O"],
        macos: &["Cmd+Shift+O"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+S"],
        macos: &["Cmd+S"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+S"],
        macos: &["Cmd+Shift+S"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Q"],
        macos: &["Cmd+Q"],
    },
];

const TAB_KEYS: [ShortcutKeys; 4] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+N"],
        macos: &["Cmd+Shift+N"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+T"],
        macos: &["Cmd+T"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+W"],
        macos: &["Cmd+W"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Tab", "Ctrl+Shift+Tab"],
        macos: &["Ctrl+Tab", "Ctrl+Shift+Tab"],
    },
];

const EDITING_KEYS: [ShortcutKeys; 8] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+B"],
        macos: &["Cmd+B"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+I"],
        macos: &["Cmd+I"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+`"],
        macos: &["Cmd+Shift+`"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+K"],
        macos: &["Cmd+K"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+I"],
        macos: &["Cmd+Shift+I"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+0", "Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4", "Ctrl+5"],
        macos: &["Cmd+0", "Cmd+1", "Cmd+2", "Cmd+3", "Cmd+4", "Cmd+5"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Z", "Ctrl+Y"],
        macos: &["Cmd+Z", "Cmd+Y"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+Z"],
        macos: &["Cmd+Shift+Z"],
    },
];

const EDITING_KEYS_EXTENDED: [ShortcutKeys; 8] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+B"],
        macos: &["Cmd+B"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+I"],
        macos: &["Cmd+I"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+`"],
        macos: &["Cmd+Shift+`"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+K"],
        macos: &["Cmd+K"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+I"],
        macos: &["Cmd+Shift+I"],
    },
    ShortcutKeys {
        windows_linux: &[
            "Ctrl+0", "Ctrl+1", "Ctrl+2", "Ctrl+3", "Ctrl+4", "Ctrl+5", "Ctrl+6",
        ],
        macos: &[
            "Cmd+0", "Cmd+1", "Cmd+2", "Cmd+3", "Cmd+4", "Cmd+5", "Cmd+6",
        ],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Z", "Ctrl+Y"],
        macos: &["Cmd+Z", "Cmd+Y"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+Z"],
        macos: &["Cmd+Shift+Z"],
    },
];

const VIEW_KEYS: [ShortcutKeys; 13] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+V"],
        macos: &["Cmd+Shift+V"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+/"],
        macos: &["Cmd+/"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+E"],
        macos: &["Cmd+E"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+R"],
        macos: &["Cmd+R"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+B"],
        macos: &["Cmd+Shift+B"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+F"],
        macos: &["Cmd+Shift+F"],
    },
    ShortcutKeys {
        windows_linux: &["F6"],
        macos: &["F6"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Alt+F"],
        macos: &["Cmd+Option+F"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+T"],
        macos: &["Cmd+Shift+T"],
    },
    ShortcutKeys {
        windows_linux: &["F7"],
        macos: &["F7"],
    },
    ShortcutKeys {
        windows_linux: &["F8"],
        macos: &["F8"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+4"],
        macos: &["Cmd+Shift+4"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+,"],
        macos: &["Cmd+,"],
    },
];

const SEARCH_KEYS: [ShortcutKeys; 3] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+F"],
        macos: &["Cmd+F"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+H"],
        macos: &["Cmd+H"],
    },
    ShortcutKeys {
        windows_linux: &["F3", "Shift+F3"],
        macos: &["F3", "Shift+F3"],
    },
];

const TABLE_KEYS: [ShortcutKeys; 4] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+M"],
        macos: &["Cmd+Shift+M"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Alt+Enter", "Ctrl+Alt+Backspace"],
        macos: &["Cmd+Option+Enter", "Cmd+Option+Backspace"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Alt+Up", "Ctrl+Alt+Down"],
        macos: &["Cmd+Option+Up", "Cmd+Option+Down"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Alt+Right", "Ctrl+Alt+Left"],
        macos: &["Cmd+Option+Right", "Cmd+Option+Left"],
    },
];

const EXPORT_KEYS: [ShortcutKeys; 7] = [
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+H"],
        macos: &["Cmd+Shift+H"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Alt+Shift+H"],
        macos: &["Cmd+Option+Shift+H"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+P"],
        macos: &["Cmd+Shift+P"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+L"],
        macos: &["Cmd+Shift+L"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+D"],
        macos: &["Cmd+Shift+D"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Shift+G"],
        macos: &["Cmd+Shift+G"],
    },
    ShortcutKeys {
        windows_linux: &["Ctrl+Alt+Shift+G"],
        macos: &["Cmd+Option+Shift+G"],
    },
];

fn build_shortcut_catalog(labels: ShortcutLabels, extended: bool) -> ShortcutCatalog {
    ShortcutCatalog {
        sections: vec![
            build_shortcut_section(
                ShortcutCategory::Files,
                labels.sections[0],
                &labels.files,
                &FILE_KEYS,
                &FILE_IDS,
            ),
            build_shortcut_section(
                ShortcutCategory::Tabs,
                labels.sections[1],
                &labels.tabs,
                &TAB_KEYS,
                &TAB_IDS,
            ),
            build_shortcut_section(
                ShortcutCategory::Editing,
                labels.sections[2],
                &labels.editing,
                if extended {
                    &EDITING_KEYS_EXTENDED
                } else {
                    &EDITING_KEYS
                },
                if extended {
                    &EDITING_IDS_EXTENDED
                } else {
                    &EDITING_IDS
                },
            ),
            build_shortcut_section(
                ShortcutCategory::View,
                labels.sections[3],
                &labels.view,
                &VIEW_KEYS,
                &VIEW_IDS,
            ),
            build_shortcut_section(
                ShortcutCategory::Search,
                labels.sections[4],
                &labels.search,
                &SEARCH_KEYS,
                &SEARCH_IDS,
            ),
            build_shortcut_section(
                ShortcutCategory::Tables,
                labels.sections[5],
                &labels.tables,
                &TABLE_KEYS,
                &TABLE_IDS,
            ),
            build_shortcut_section(
                ShortcutCategory::Export,
                labels.sections[6],
                &labels.export,
                &EXPORT_KEYS,
                &EXPORT_IDS,
            ),
        ],
    }
}

fn build_shortcut_section(
    category: ShortcutCategory,
    title: &'static str,
    actions: &[&'static str],
    keys: &[ShortcutKeys],
    ids: &[&'static [&'static str]],
) -> ShortcutSection {
    debug_assert_eq!(actions.len(), keys.len());
    debug_assert_eq!(actions.len(), ids.len());
    ShortcutSection {
        category,
        label: title,
        actions: actions
            .iter()
            .zip(keys.iter())
            .zip(ids.iter())
            .map(|((&label, keys), &ids)| {
                debug_assert_eq!(ids.len(), keys.windows_linux.len());
                debug_assert_eq!(ids.len(), keys.macos.len());
                ShortcutAction {
                    label,
                    ids,
                    windows_linux: keys.windows_linux,
                    macos: keys.macos,
                }
            })
            .collect(),
    }
}

fn shortcut_labels(lang: Language) -> ShortcutLabels {
    match lang {
        Language::Ko => ShortcutLabels {
            sections: ["파일", "탭", "편집 중", "보기", "검색", "표", "내보내기"],
            files: [
                "새로 만들기",
                "열기",
                "폴더 열기",
                "저장",
                "다른 이름으로 저장",
                "종료",
            ],
            tabs: ["새 탭", "새 탭에서 열기", "탭 닫기", "다음/이전 탭"],
            editing: [
                "굵게",
                "기울임꼴",
                "인라인 코드",
                "링크",
                "이미지",
                "문단 / 제목",
                "실행 취소/다시 실행",
                "다시 실행",
            ],
            view: [
                "보기 모드 전환",
                t(lang, Msg::ItemSourceSplitPreview),
                "시각 편집 모드",
                "읽기 모드",
                "사이드바",
                "파일",
                "개요",
                "파일 필터",
                "테마",
                "집중 모드",
                "타자기 모드",
                "코드 줄 번호",
                "환경 설정",
            ],
            search: ["찾기", "바꾸기", "다음/이전 검색 결과"],
            tables: ["표 서식 지정", "행 추가/삭제", "행 이동", "열 추가/삭제"],
            export: ["HTML", "일반 HTML", "PDF", "LaTeX", "DOCX", "PNG", "JPEG"],
        },
        Language::En => ShortcutLabels {
            sections: [
                "Files", "Tabs", "Editing", "View", "Search", "Tables", "Export",
            ],
            files: ["New", "Open", "Open Folder", "Save", "Save As", "Exit"],
            tabs: [
                "New Tab",
                "Open in New Tab",
                "Close Tab",
                "Next/Previous Tab",
            ],
            editing: [
                "Bold",
                "Italic",
                "Inline Code",
                "Link",
                "Image",
                "Paragraph / Headings",
                "Undo/Redo",
                "Redo",
            ],
            view: [
                "Cycle View Mode",
                t(lang, Msg::ItemSourceSplitPreview),
                "Visual Edit Mode",
                "Read Mode",
                "Sidebar",
                "Files",
                "Outline",
                "Filter Files",
                "Theme",
                "Focus Mode",
                "Typewriter Mode",
                "Code Line Numbers",
                "Preferences",
            ],
            search: ["Find", "Replace", "Next/Previous Match"],
            tables: [
                "Format Table",
                "Add/Delete Row",
                "Move Row",
                "Add/Delete Column",
            ],
            export: ["HTML", "Plain HTML", "PDF", "LaTeX", "DOCX", "PNG", "JPEG"],
        },
        Language::ZhHans => ShortcutLabels {
            sections: ["文件", "标签页", "编辑", "视图", "搜索", "表格", "导出"],
            files: ["新建", "打开", "打开文件夹", "保存", "另存为", "退出"],
            tabs: [
                "新建标签页",
                "在新标签页中打开",
                "关闭标签页",
                "下一个/上一个标签页",
            ],
            editing: [
                "粗体",
                "斜体",
                "行内代码",
                "链接",
                "图片",
                "段落 / 标题",
                "撤销/重做",
                "重做",
            ],
            view: [
                "切换视图模式",
                t(lang, Msg::ItemSourceSplitPreview),
                "可视化编辑模式",
                "阅读模式",
                "侧边栏",
                "文件",
                "大纲",
                "筛选文件",
                "主题",
                "专注模式",
                "打字机模式",
                "代码行号",
                "首选项",
            ],
            search: ["查找", "替换", "下一个/上一个匹配"],
            tables: ["格式化表格", "添加/删除行", "移动行", "添加/删除列"],
            export: ["HTML", "纯 HTML", "PDF", "LaTeX", "DOCX", "PNG", "JPEG"],
        },
        Language::ZhHant => ShortcutLabels {
            sections: ["檔案", "分頁", "編輯", "檢視", "搜尋", "表格", "匯出"],
            files: ["新增", "開啟", "開啟資料夾", "儲存", "另存新檔", "結束"],
            tabs: [
                "新增分頁",
                "在新分頁中開啟",
                "關閉分頁",
                "下一個/上一個分頁",
            ],
            editing: [
                "粗體",
                "斜體",
                "行內程式碼",
                "連結",
                "圖片",
                "段落 / 標題",
                "復原/重做",
                "重做",
            ],
            view: [
                "切換檢視模式",
                t(lang, Msg::ItemSourceSplitPreview),
                "視覺化編輯模式",
                "閱讀模式",
                "側邊欄",
                "檔案",
                "大綱",
                "篩選檔案",
                "主題",
                "專注模式",
                "打字機模式",
                "程式碼行號",
                "偏好設定",
            ],
            search: ["尋找", "取代", "下一個/上一個符合項目"],
            tables: ["格式化表格", "新增/刪除列", "移動列", "新增/刪除欄"],
            export: ["HTML", "純 HTML", "PDF", "LaTeX", "DOCX", "PNG", "JPEG"],
        },
        Language::Ja => ShortcutLabels {
            sections: [
                "ファイル",
                "タブ",
                "編集",
                "表示",
                "検索",
                "表",
                "エクスポート",
            ],
            files: [
                "新規作成",
                "開く",
                "フォルダーを開く",
                "保存",
                "名前を付けて保存",
                "終了",
            ],
            tabs: [
                "新しいタブ",
                "新しいタブで開く",
                "タブを閉じる",
                "次/前のタブ",
            ],
            editing: [
                "太字",
                "斜体",
                "インラインコード",
                "リンク",
                "画像",
                "段落 / 見出し",
                "元に戻す/やり直す",
                "やり直す",
            ],
            view: [
                "表示モード切替",
                t(lang, Msg::ItemSourceSplitPreview),
                "ビジュアル編集モード",
                "閲覧モード",
                "サイドバー",
                "ファイル",
                "アウトライン",
                "ファイル絞り込み",
                "テーマ",
                "集中モード",
                "タイプライターモード",
                "コード行番号",
                "設定",
            ],
            search: ["検索", "置換", "次/前の一致"],
            tables: ["表の整形", "行の追加/削除", "行の移動", "列の追加/削除"],
            export: [
                "HTML",
                "プレーンHTML",
                "PDF",
                "LaTeX",
                "DOCX",
                "PNG",
                "JPEG",
            ],
        },
        Language::Fr => ShortcutLabels {
            sections: [
                "Fichiers",
                "Onglets",
                "Edition",
                "Affichage",
                "Recherche",
                "Tableaux",
                "Exportation",
            ],
            files: [
                "Nouveau",
                "Ouvrir",
                "Ouvrir un dossier",
                "Enregistrer",
                "Enregistrer sous",
                "Quitter",
            ],
            tabs: [
                "Nouvel onglet",
                "Ouvrir dans un nouvel onglet",
                "Fermer l'onglet",
                "Onglet suivant/precedent",
            ],
            editing: [
                "Gras",
                "Italique",
                "Code en ligne",
                "Lien",
                "Image",
                "Paragraphe / Titres",
                "Annuler/Retablir",
                "Retablir",
            ],
            view: [
                "Changer le mode",
                t(lang, Msg::ItemSourceSplitPreview),
                "Mode edition visuelle",
                "Mode lecture",
                "Barre laterale",
                "Fichiers",
                "Plan",
                "Filtrer les fichiers",
                "Theme",
                "Mode concentre",
                "Mode machine a ecrire",
                "Numeros de ligne",
                "Preferences",
            ],
            search: [
                "Rechercher",
                "Remplacer",
                "Correspondance suivante/precedente",
            ],
            tables: [
                "Formater le tableau",
                "Ajouter/Supprimer une ligne",
                "Deplacer la ligne",
                "Ajouter/Supprimer une colonne",
            ],
            export: ["HTML", "HTML simple", "PDF", "LaTeX", "DOCX", "PNG", "JPEG"],
        },
        Language::De => ShortcutLabels {
            sections: [
                "Dateien",
                "Tabs",
                "Bearbeitung",
                "Ansicht",
                "Suche",
                "Tabellen",
                "Export",
            ],
            files: [
                "Neu",
                "Oeffnen",
                "Ordner oeffnen",
                "Speichern",
                "Speichern unter",
                "Beenden",
            ],
            tabs: [
                "Neuer Tab",
                "In neuem Tab oeffnen",
                "Tab schliessen",
                "Naechster/Vorheriger Tab",
            ],
            editing: [
                "Fett",
                "Kursiv",
                "Inline-Code",
                "Link",
                "Bild",
                "Absatz / Ueberschriften",
                "Rueckgaengig/Wiederholen",
                "Wiederholen",
            ],
            view: [
                "Ansichtsmodus wechseln",
                t(lang, Msg::ItemSourceSplitPreview),
                "Visueller Bearbeitungsmodus",
                "Lesemodus",
                "Seitenleiste",
                "Dateien",
                "Gliederung",
                "Dateien filtern",
                "Design",
                "Fokusmodus",
                "Schreibmaschinenmodus",
                "Zeilennummern",
                "Einstellungen",
            ],
            search: ["Suchen", "Ersetzen", "Naechster/Vorheriger Treffer"],
            tables: [
                "Tabelle formatieren",
                "Zeile hinzufuegen/loeschen",
                "Zeile verschieben",
                "Spalte hinzufuegen/loeschen",
            ],
            export: [
                "HTML",
                "Einfaches HTML",
                "PDF",
                "LaTeX",
                "DOCX",
                "PNG",
                "JPEG",
            ],
        },
        Language::Es => ShortcutLabels {
            sections: [
                "Archivos", "Pestanas", "Edicion", "Ver", "Busqueda", "Tablas", "Exportar",
            ],
            files: [
                "Nuevo",
                "Abrir",
                "Abrir carpeta",
                "Guardar",
                "Guardar como",
                "Salir",
            ],
            tabs: [
                "Nueva pestana",
                "Abrir en nueva pestana",
                "Cerrar pestana",
                "Pestana siguiente/anterior",
            ],
            editing: [
                "Negrita",
                "Cursiva",
                "Codigo en linea",
                "Enlace",
                "Imagen",
                "Párrafo / Encabezados",
                "Deshacer/Rehacer",
                "Rehacer",
            ],
            view: [
                "Cambiar modo de vista",
                t(lang, Msg::ItemSourceSplitPreview),
                "Modo edicion visual",
                "Modo lectura",
                "Barra lateral",
                "Archivos",
                "Esquema",
                "Filtrar archivos",
                "Tema",
                "Modo concentracion",
                "Modo maquina de escribir",
                "Numeros de linea",
                "Preferencias",
            ],
            search: ["Buscar", "Reemplazar", "Coincidencia siguiente/anterior"],
            tables: [
                "Formatear tabla",
                "Agregar/Eliminar fila",
                "Mover fila",
                "Agregar/Eliminar columna",
            ],
            export: ["HTML", "HTML simple", "PDF", "LaTeX", "DOCX", "PNG", "JPEG"],
        },
    }
}

/// Localised, human-readable name of a sidebar tab (used in status messages
/// and the preferences summary).
pub fn sidebar_tab_label(lang: Language, tab: SidebarTab) -> &'static str {
    match (lang, tab) {
        (Language::Ko, SidebarTab::Files) => "파일",
        (Language::Ko, SidebarTab::Outline) => "개요",
        (Language::En, SidebarTab::Files) => "files",
        (Language::En, SidebarTab::Outline) => "outline",
        (Language::ZhHans, SidebarTab::Files) => "文件",
        (Language::ZhHans, SidebarTab::Outline) => "大纲",
        (Language::ZhHant, SidebarTab::Files) => "檔案",
        (Language::ZhHant, SidebarTab::Outline) => "大綱",
        (Language::Ja, SidebarTab::Files) => "ファイル",
        (Language::Ja, SidebarTab::Outline) => "アウトライン",
        (Language::Fr, SidebarTab::Files) => "fichiers",
        (Language::Fr, SidebarTab::Outline) => "plan",
        (Language::De, SidebarTab::Files) => "Dateien",
        (Language::De, SidebarTab::Outline) => "Gliederung",
        (Language::Es, SidebarTab::Files) => "archivos",
        (Language::Es, SidebarTab::Outline) => "esquema",
    }
}

// ---------------------------------------------------------------------------
// English
// ---------------------------------------------------------------------------

fn en(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "Updates",
        Msg::PrefPanelAutomaticUpdateDownloads => "Automatically download updates",
        Msg::PrefPanelUpdateCheckHint => {
            "Checks every 5 hours. Downloaded updates wait for your restart confirmation."
        }
        Msg::PrefPanelManualUpdateHint => {
            "Checks every 5 hours. This installation uses manual downloads in your browser."
        }
        Msg::StatusUpdateReady => "Markion {0} is ready — restart to update",
        Msg::StatusUpdateInstalling => "Installing update…",
        Msg::DialogUpdateReadyTitle => "Update ready",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} has been downloaded and verified. Restart now to install, or continue working and update later."
        }
        Msg::DialogButtonRestartAndUpdate => "Restart and Update",

        Msg::PrefPanelLineSpacing => "Line spacing (100% = default)",
        Msg::StatusLineSpacing => "Line spacing: {0}",
        Msg::MenuFile => "File",
        Msg::MenuEdit => "Edit",
        Msg::MenuView => "View",
        Msg::MenuParagraph => "Paragraph",
        Msg::CompactApplicationMenu => "Application menu",
        Msg::CompactAllMenus => "All menus",
        Msg::PrefPanelCompactInterface => "Compact interface",
        Msg::PrefPanelInterfaceZoom => "Interface zoom",
        Msg::PrefPanelCompactTranslucency => "Translucent interface",
        Msg::CompactShowSidebar => "Show sidebar",
        Msg::CompactHideSidebar => "Hide sidebar",
        Msg::MenuFormat => "Format",
        Msg::MenuExport => "Export",
        Msg::MenuRepository => "Backup and Sync",
        Msg::MenuHelp => "Help",

        Msg::ItemNew => "New",
        Msg::ItemOpen => "Open",
        Msg::ItemOpenFolder => "Open Folder",
        Msg::ItemOpenRecent => "Open Recent",
        Msg::ItemOpenRecentEmpty => "(No recent files)",
        Msg::ItemClearRecentFiles => "Clear Recent Files",
        Msg::ItemSave => "Save",
        Msg::ItemSaveAs => "Save As",
        Msg::ItemSaveToPath => "Save to New Path…",
        Msg::MacSavePathHint => {
            "Enter a full path including the filename. You can start with ~/. Existing files are kept."
        }
        Msg::MacSavePathInvalid => "Check the filename and use an existing folder.",
        Msg::ItemGitSyncSetup => "Turn On Backup and Sync",
        Msg::ItemGitSyncNow => "Sync Now",
        Msg::ItemGitResolveConflict => "Choose Note Versions",
        Msg::ItemNewTab => "New Tab",
        Msg::ItemOpenInNewTab => "Open in New Tab",
        Msg::ItemCloseTab => "Close Tab",
        Msg::ItemNextTab => "Next Tab",
        Msg::ItemPrevTab => "Previous Tab",
        Msg::ItemExit => "Exit",

        Msg::ItemUndo => "Undo",
        Msg::ItemRedo => "Redo",
        Msg::ItemCopy => "Copy",
        Msg::ItemCut => "Cut",
        Msg::ItemPaste => "Paste",
        Msg::ItemPastePlain => "Paste as Plain Text",
        Msg::ItemSelectAll => "Select All",
        Msg::ItemPreviewCopyPlain => "Copy as Plain Text",
        Msg::ItemPreviewCopyMarkdown => "Copy as Markdown",
        Msg::ItemPreviewCopyHtml => "Copy as HTML",
        Msg::ItemPreviewSelectAll => "Select All",
        Msg::ItemPreviewCopyLinkAddress => "Copy Link Address",
        Msg::ItemCopyCode => "Copy",
        Msg::ItemTabClose => "Close Tab",
        Msg::ItemTabCloseOthers => "Close Other Tabs",
        Msg::ItemTabCloseToTheRight => "Close Tabs to the Right",
        Msg::ItemTabRename => "Rename",
        Msg::ItemTabCopyPath => "Copy File Path",
        Msg::ItemTabRevealInFileManager => "Show in File Manager",

        Msg::ItemToggleView => "Cycle View Mode",
        Msg::ItemSourceSplitPreview => "Source/Split Preview",
        Msg::ItemVisualEditMode => "Visual Edit Mode",
        Msg::ItemReadMode => "Read Mode",
        Msg::ItemToggleSidebar => "Toggle Sidebar",
        Msg::ItemFiles => "Files",
        Msg::ItemOutline => "Outline",
        Msg::ItemFocusMode => "Focus Mode",
        Msg::ItemTypewriterMode => "Typewriter Mode",
        Msg::ItemCodeLineNumbers => "Code Line Numbers",
        Msg::ItemFind => "Find",
        Msg::ItemReplace => "Replace",
        Msg::ItemFindNext => "Find Next",
        Msg::ItemFindPrevious => "Find Previous",
        Msg::ItemCycleTheme => "Cycle Theme",
        Msg::ItemLanguage => "Language",

        Msg::ItemBold => "Bold",
        Msg::ItemItalic => "Italic",
        Msg::ItemInlineCode => "Inline Code",
        Msg::ItemStrikethrough => "Strikethrough",
        Msg::ItemUnderline => "Underline",
        Msg::ItemInlineMath => "Inline Math",
        Msg::ItemSuperscript => "Superscript",
        Msg::ItemSubscript => "Subscript",
        Msg::ItemClearFormatting => "Clear Formatting",
        Msg::ShowOutlinePane => "Show outline",
        Msg::HideOutlinePane => "Hide outline",
        Msg::ContextTableRow => "Row",
        Msg::ContextTableColumn => "Column",
        Msg::ItemLink => "Link",
        Msg::ItemImage => "Image",
        Msg::ItemParagraph => "Paragraph",
        Msg::ItemH1 => "H1",
        Msg::ItemH2 => "H2",
        Msg::ItemH3 => "H3",
        Msg::ItemH4 => "H4",
        Msg::ItemH5 => "H5",
        Msg::ItemH6 => "H6",
        Msg::ItemBullets => "Bullets",
        Msg::ItemNumbers => "Numbers",
        Msg::ItemTask => "Task",
        Msg::ItemQuote => "Quote",
        Msg::ItemCodeFence => "Code Fence",
        Msg::ItemFormatTable => "Format Table",
        Msg::ItemAddTableRow => "Add Table Row",
        Msg::ItemDeleteTableRow => "Delete Table Row",
        Msg::ItemMoveRowUp => "Move Row Up",
        Msg::ItemMoveRowDown => "Move Row Down",
        Msg::ItemAddTableColumn => "Add Table Column",
        Msg::ItemDeleteTableColumn => "Delete Table Column",

        Msg::ItemExportMarkdown => "Export Markdown",
        Msg::ItemExportHtml => "Export HTML",
        Msg::ItemExportPlainHtml => "Export Plain HTML",
        Msg::ItemExportPdf => "Export PDF",
        Msg::ItemExportLatex => "Export LaTeX",
        Msg::ItemExportDocx => "Export DOCX",
        Msg::ItemExportPng => "Export PNG",
        Msg::ItemExportJpeg => "Export JPEG",
        Msg::ItemPublishWechat => "Publish & Export (MarkNice)",
        Msg::ItemOrganizeLocalImages => "Organize Local Images…",

        Msg::ItemPreferences => "Preferences",
        Msg::ItemResetPreferences => "Reset Preferences",
        Msg::ItemKeyboardShortcuts => "Keyboard Shortcuts",
        Msg::ItemAboutMarkion => "About Markion",
        Msg::ItemCheckForUpdates => "Check for Updates…",
        Msg::ItemMarkdownReference => "Markdown Reference",
        Msg::ItemReportIssue => "Report an Issue",
        Msg::ItemOnlineDocs => "Online Documentation",
        Msg::EmptyDraftPrompt => "Start writing…",
        Msg::ItemExamplesTemplates => "Examples and Templates",
        Msg::ExamplesGalleryGuides => "Guides",
        Msg::ExamplesGalleryTemplates => "Templates",
        Msg::ExamplesGalleryClose => "Close",
        Msg::StatusExamplesMissing => {
            "Bundled examples are missing. Reinstall Markion to restore assets/examples."
        }

        Msg::LabelEditor => "Editor",
        Msg::LabelPreview => "Preview",
        Msg::LabelFiles => "Files",
        Msg::LabelOutline => "Outline",
        Msg::LabelTable => "Table",
        Msg::LabelYaml => "YAML",
        Msg::VisualTableDeleteTable => "-Tbl",
        Msg::LabelImageAlt => "Alt text",
        Msg::LabelImageDestination => "Destination",
        Msg::LabelImageTitle => "Title",
        Msg::CodeLanguage => "language",
        Msg::CodePlainText => "Plain text",
        Msg::CodeLanguageHint => "Search or enter language",
        Msg::CodeUseLanguage => "Use “{0}”",

        Msg::SearchFind => "Find",
        Msg::SearchReplace => "Replace",
        Msg::SearchPrev => "Prev",
        Msg::SearchNext => "Next",
        Msg::SearchAll => "All",
        Msg::SearchLiteral => "Text",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "Close",
        Msg::SearchMoveGrip => "Drag to move · double-click to reset",
        Msg::SearchMatchCase => "Match case",
        Msg::SearchUseRegex => "Regular expression",
        Msg::SearchReplaceCurrent => "Replace",
        Msg::SearchReplaceAll => "Replace all",
        Msg::SearchUpdating => "Updating results…",
        Msg::SearchInvalidRegex => "Invalid regular expression: {0}",
        Msg::SearchReadReplaceUnavailable => {
            "Read mode searches rendered text; replacement is unavailable."
        }
        Msg::StatusCaseSensitiveFind => "Case-sensitive find",
        Msg::StatusCaseInsensitiveFind => "Case-insensitive find",

        Msg::StatusReady => "Ready",
        Msg::StatusContextBranch => "Branch {0}",
        Msg::DialogOrganizeImagesTitle => "Copy local images into the asset folder?",
        Msg::DialogOrganizeImagesDetail => {
            "{0} local image(s) outside the publishing preview scope will be copied into the document's asset folder and their links rewritten."
        }
        Msg::DialogButtonOrganize => "Organize",
        Msg::StatusOrganizeCompleted => {
            "Organized {0} local image(s); the document is not saved yet."
        }
        Msg::StatusOrganizePartial => "Organized {0} local image(s); {1} could not be copied.",
        Msg::StatusContextCharacters => "Chars {0}",
        Msg::StatusContextWords => "Words {0}",
        Msg::StatusContextLineColumn => "Ln {0}, Col {1}",
        Msg::StatusRecoveryAvailable => "Recovery available",
        Msg::StatusRecoveredDocument => "Recovered unsaved document",
        Msg::StatusRecoveryDiscarded => "Recovery discarded",
        Msg::StatusWaitingFileTreeConfirm => "Waiting for file tree confirmation...",
        Msg::StatusOpenCanceled => "Open canceled",
        Msg::StatusOpenFolderCanceled => "Open Folder canceled",
        Msg::StatusJumpedToHeading => "Jumped to heading",
        Msg::StatusNewDocument => "New document",
        Msg::StatusOpening => "Opening...",
        Msg::StatusImageLoading => "Loading image…",
        Msg::StatusImageActionUnavailable => "This action is unavailable for image tabs",
        Msg::StatusUnsupportedFile => "Unsupported file type: {0}",
        Msg::StatusImageUnavailable => "Image unavailable: {0} ({1})",
        Msg::StatusOpeningFolder => "Opening folder...",
        Msg::StatusChoosingSaveLocation => "Choose a save location. Press Esc to cancel.",
        Msg::MacSaveLocationHint => "⇧⌘G to go to a folder · Esc to cancel",
        Msg::StatusEditMode => "Source mode",
        Msg::StatusVisualEditMode => "Visual edit mode",
        Msg::StatusSplitPreviewMode => "Split preview mode",
        Msg::StatusReadMode => "Read mode",
        Msg::StatusSidebarShown => "Sidebar shown",
        Msg::StatusSidebarHidden => "Sidebar hidden",
        Msg::StatusOutlineShown => "Outline shown",
        Msg::StatusOutlineHidden => "Outline hidden",
        Msg::StatusFileTreeShown => "File tree shown",
        Msg::StatusFileTreeHidden => "File tree hidden",
        Msg::StatusFilteringFiles => "Filtering files",
        Msg::StatusFileTreeRefreshed => "File tree refreshed",
        Msg::StatusFileTreeDuplicated => "Duplicated {0}",
        Msg::StatusFileTreeDuplicateFailed => "Could not duplicate: {0}",
        Msg::StatusSelectTreeEntryFirst => "Select a file tree entry first",
        Msg::StatusSaveBeforeRename => "Save the active document before renaming it",
        Msg::StatusSaveBeforeMove => "Save unsaved documents in the moved files before moving",
        Msg::StatusWaitingDeleteConfirm => "Waiting for delete confirmation...",
        Msg::StatusDeleteCanceled => "Delete canceled",
        Msg::StatusAboutMarkion => "About Markion",
        Msg::StatusMarkdownReference => "Markdown reference",
        Msg::StatusUpdateChecking => "Checking for updates…",
        Msg::StatusUpdateUpToDate => "Markion is up to date",
        Msg::StatusUpdateAvailable => "Update available: {0}",
        Msg::StatusUpdateCheckFailed => "Update check failed: {0}",
        Msg::StatusUpdateDownloading => "Downloading and verifying Markion {0}…",
        Msg::StatusUpdateInstallFailed => "Automatic update failed: {0}",
        Msg::StatusUpdateInstalledRestart => "Update installed — restart Markion to finish",
        Msg::StatusKeyboardShortcuts => "Keyboard shortcuts",
        Msg::StatusUndo => "Undo",
        Msg::StatusNothingToUndo => "Nothing to undo",
        Msg::StatusRedo => "Redo",
        Msg::StatusNothingToRedo => "Nothing to redo",
        Msg::StatusNoFormattingChange => "No formatting change",
        Msg::StatusNoTableAtCursor => "No table at cursor",
        Msg::StatusTableAlreadyFormatted => "Table already formatted",
        Msg::StatusWaitingConfirm => "Waiting for confirmation...",
        Msg::StatusCanceled => "Canceled",
        Msg::StatusExitingMarkion => "Exiting Markion",
        Msg::StatusWaitingExitConfirm => "Waiting for exit confirmation...",
        Msg::StatusExitCanceled => "Exit canceled",
        Msg::StatusWaitingQuitConfirm => "Waiting for quit confirmation...",
        Msg::StatusEditingFindQuery => "Editing find query",
        Msg::StatusEditingReplacement => "Editing replacement",
        Msg::StatusEditing => "Editing",
        Msg::StatusIndentedSelection => "Indented selection",
        Msg::StatusOutdentedSelection => "Outdented selection",
        Msg::StatusNothingToIndent => "Nothing to indent",
        Msg::StatusNothingToOutdent => "Nothing to outdent",
        Msg::StatusNoEdit => "No edit",
        Msg::StatusClipboardEmpty => "Clipboard is empty",
        Msg::StatusCopiedSelection => "Copied selection",
        Msg::StatusCopiedPreviewPlain => "Copied selection as plain text",
        Msg::StatusCopiedPreviewMarkdown => "Copied selection as Markdown",
        Msg::StatusCopiedPreviewHtml => "Copied selection as HTML",
        Msg::StatusCopiedLinkAddress => "Copied link address",
        Msg::StatusCodeCopied => "Code copied",
        Msg::StatusPreviewSelectedAll => "Selected all preview text",
        Msg::StatusNothingToCopy => "Nothing selected to copy",
        Msg::StatusCutSelection => "Cut selection",
        Msg::StatusNothingToCut => "Nothing selected to cut",
        Msg::StatusComposing => "Composing",
        Msg::StatusSelectedTreeEntry => "Selected file tree entry",
        Msg::StatusNoMatchSelected => "No match selected",
        Msg::StatusReplacedCurrent => "Replaced current match",
        Msg::StatusNoMatchesToReplace => "No matches to replace",
        Msg::StatusFindQueryEmpty => "Find query is empty",
        Msg::StatusNoMatches => "No matches",

        Msg::StatusFmtBold => "Bold",
        Msg::StatusFmtItalic => "Italic",
        Msg::StatusFmtInlineCode => "Inline code",
        Msg::StatusFmtLink => "Insert link",
        Msg::StatusFmtImage => "Insert image",
        Msg::StatusFmtParagraph => "Paragraph",
        Msg::StatusFmtHeading => "Heading {0}",
        Msg::StatusFmtBulletedList => "Bulleted list",
        Msg::StatusFmtNumberedList => "Numbered list",
        Msg::StatusFmtTaskList => "Task list",
        Msg::StatusFmtBlockQuote => "Block quote",
        Msg::StatusFmtCodeBlock => "Code block",
        Msg::StatusFmtFormatTable => "Format table",
        Msg::StatusFmtAddRow => "Add table row",
        Msg::StatusFmtDeleteRow => "Delete table row",
        Msg::StatusFmtMoveRowUp => "Move table row up",
        Msg::StatusFmtMoveRowDown => "Move table row down",
        Msg::StatusFmtAddColumn => "Add table column",
        Msg::StatusFmtDeleteColumn => "Delete table column",
        Msg::StatusFocusModeOn => "Focus mode on",
        Msg::StatusFocusModeOff => "Focus mode off",
        Msg::StatusTypewriterModeOn => "Typewriter mode on",
        Msg::StatusTypewriterModeOff => "Typewriter mode off",
        Msg::StatusCodeLineNumbersOn => "Code line numbers on",
        Msg::StatusCodeLineNumbersOff => "Code line numbers off",
        Msg::StatusRegexFind => "Regex find",
        Msg::StatusLiteralFind => "Literal find",
        Msg::StatusPreferences => "Preferences",
        Msg::StatusWaitingPreferenceResetConfirm => "Waiting for preference reset confirmation...",
        Msg::StatusPreferencesReset => "Preferences reset",
        Msg::StatusPreviewAdaptiveWidthOn => "Preview adaptive width on",
        Msg::StatusPreviewAdaptiveWidthOff => "Preview adaptive width off",
        Msg::StatusSyncScrollOn => "Sync scroll on",
        Msg::StatusSyncScrollOff => "Sync scroll off",
        Msg::StatusShowHiddenFilesOn => "Show hidden files on",
        Msg::StatusShowHiddenFilesOff => "Show hidden files off",
        Msg::StatusShowCodeFilesOn => "Show code files on",
        Msg::StatusShowCodeFilesOff => "Show code files off",
        Msg::StatusStableVisualInlineOn => "Inline syntax stays hidden",
        Msg::StatusStableVisualInlineOff => "Inline syntax reveals while editing",
        Msg::StatusOpenInCurrentTabOn => "Open in current tab on",
        Msg::StatusOpenInCurrentTabOff => "Open in current tab off",
        Msg::StatusMarkdownAutoPairOn => "Markdown auto-pair on",
        Msg::StatusMarkdownAutoPairOff => "Markdown auto-pair off",
        Msg::StatusSilentSaveOn => "Auto-save to file on",
        Msg::StatusSilentSaveOff => "Auto-save to file off (recovery only)",
        Msg::StatusAutoSaveDelay => "Auto-save delay: {0}s",
        Msg::StatusEditorFontSize => "Source font size: {0}",
        Msg::StatusRenderedFontSize => "Reading font size: {0}",
        Msg::StatusParagraphSpacing => "Paragraph spacing: {0}",
        Msg::StatusCodeThemeLight => "Code highlight theme: Light",
        Msg::StatusCodeThemeDark => "Code highlight theme: Dark",
        Msg::StatusCodeWrapOn => "Code line wrapping on",
        Msg::StatusCodeWrapOff => "Code line wrapping off",
        Msg::StatusCodeFontSize => "Code font size: {0}",
        Msg::StatusCodeFontSizeFollowReading => "Code font size now follows the reading size",
        Msg::StatusPreferenceResetCanceled => "Preference reset canceled",
        Msg::StatusLanguageSet => "Language set",
        Msg::StatusRecentFilesCleared => "Recent files cleared",

        Msg::StatusRecoveryFailed => "Recovery failed: {0}",
        Msg::StatusOpened => "Opened {0}",
        Msg::StatusOpenFailed => "Open failed: {0}",
        Msg::StatusOpenedFolder => "Opened folder {0}",
        Msg::StatusWorkspaceFolderMissing => "Folder no longer available: {0}",
        Msg::StatusOpenFolderFailed => "Open folder failed: {0}",
        Msg::StatusAutoSaved => "Auto-saved {0}",
        Msg::StatusRecoverySaved => "Recovery saved {0}",
        Msg::StatusAutoSaveFailed => "Auto-save failed: {0}",
        Msg::StatusFindFailed => "Find failed: {0}",
        Msg::StatusPreferencesSaveFailed => "Preferences save failed: {0}",
        Msg::StatusSampleThemeSaveFailed => "Sample theme save failed: {0}",
        Msg::StatusSaved => "Saved {0}",
        Msg::StatusSaveFailed => "Save failed: {0}",
        Msg::StatusGitSyncRunning => "Synchronizing notes…",
        Msg::StatusGitSyncComplete => "Backup and sync complete",
        Msg::StatusGitSyncFailed => "Backup and sync needs attention: {0}",
        Msg::StatusGitSyncNotConfigured => "Backup and sync is off for this workspace",
        Msg::StatusGitSyncConfigured => "Backup and sync is ready for {0}",
        Msg::StatusGitIncoming => "{0} incoming updates are ready to sync",
        Msg::StatusGitAuthenticationPaused => "Background checks paused until you reconnect",
        Msg::StatusGitWorkspaceUpdating => "Not saved. Retry after sync or save to another folder.",
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\nBranch: {1}\nCurrent Git changes: {2}\n\nMarkion will include tracked files plus new Markdown, text, and supported images in this repository. Hidden files, symlinks, nested repositories, and unrelated binaries require attention."
        }
        Msg::DialogGitConflictDetail => {
            "Choose which version to keep for {0}. You can finish the merge after every conflict is resolved."
        }
        Msg::StatusSaveCanceled => "Save canceled",
        Msg::StatusExportCanceled => "Export canceled",
        Msg::StatusChoosingExportLocation => "Choosing .{0} export location...",
        Msg::StatusFetchingExportImages => "Fetching remote images for export…",
        Msg::StatusExported => "Exported {0}",
        Msg::StatusExportedEngine => "Exported {0} (pandoc engine)",
        Msg::StatusExportedBuiltin => "Exported {0} (built-in writer)",
        Msg::StatusExportedBuiltinPandocMissing => {
            "Exported {0} (built-in writer — pandoc not found; install pandoc for richer output)"
        }
        Msg::StatusExportedBuiltinConversionFailed => {
            "Exported {0} (built-in writer — pandoc conversion failed)"
        }
        Msg::StatusExportFailed => "Export failed: {0}",
        Msg::StatusPublishingOpening => "Opening the local WeChat publishing workspace…",
        Msg::StatusOrganizeRequiresSave => "Save the document before organizing local images.",
        Msg::StatusOrganizeNothingToDo => "No local images need organizing.",
        Msg::StatusOrganizeWaitingConfirm => "Waiting for confirmation to organize local images…",
        Msg::StatusOrganizeCanceled => "Organizing canceled.",
        Msg::StatusPublishingOpened => "Opened the local WeChat publishing workspace",
        Msg::StatusPublishSetupFailed => "Publishing workspace setup failed: {0}",
        Msg::StatusPublishLaunchFailed => "Could not open the default browser: {0}",
        Msg::StatusCreated => "Created {0}",
        Msg::StatusCreateFileFailed => "Create file failed: {0}",
        Msg::StatusCreateFolderFailed => "Create folder failed: {0}",
        Msg::StatusRenamedTo => "Renamed to {0}",
        Msg::StatusRenameFailed => "Rename failed: {0}",
        Msg::StatusDeleted => "Deleted {0}",
        Msg::StatusDeleteFailed => "Delete failed: {0}",
        Msg::StatusShownInFileManager => "Shown in system file manager: {0}",
        Msg::StatusCopiedPath => "Copied path: {0}",
        Msg::StatusCopiedRelativePath => "Copied relative path: {0}",
        Msg::StatusCopyPathFailed => "Could not copy the path: {0}",
        Msg::StatusMovedTo => "Moved to {0}",
        Msg::StatusMoveFailed => "Move failed: {0}",
        Msg::StatusMoveNameCollision => "An entry named {0} already exists in the destination",
        Msg::StatusMoveInvalid => "That drop target cannot receive this entry",
        Msg::StatusShowInFileManagerFailed => "Show in system file manager failed: {0}",
        Msg::StatusTheme => "Theme: {0}",
        Msg::StatusSystemLightTheme => "Light theme: {0}",
        Msg::StatusSystemDarkTheme => "Dark theme: {0}",
        Msg::StatusMatches => "{0} matches",
        Msg::StatusReplaceFailed => "Replace failed: {0}",
        Msg::StatusReplacedMatches => "Replaced {0} matches",
        Msg::StatusMatchPosition => "Match {0} of {1} at {2}:{3}",
        Msg::StatusFilesVisible => "{0} files visible",
        Msg::StatusFileMatches => "{0} file matches",

        Msg::DialogButtonOk => "OK",
        Msg::DialogButtonCancel => "Cancel",
        Msg::DialogButtonEnableGitSync => "Turn On Backup and Sync",
        Msg::DialogButtonThisComputer => "This Computer's Version",
        Msg::DialogButtonRemoteVersion => "Synced Version",
        Msg::DialogButtonFinishMerge => "Finish and Continue Sync",
        Msg::DialogButtonFinishAndPush => "Finish and Upload",
        Msg::DialogButtonAbortMerge => "Undo This Sync Attempt",
        Msg::DialogButtonDiscard => "Discard",
        Msg::DialogButtonDelete => "Delete",
        Msg::DialogButtonReset => "Reset",
        Msg::DialogButtonRestore => "Restore",
        Msg::DialogButtonSave => "Save",
        Msg::DialogButtonDontSave => "Don't Save",
        Msg::DialogButtonExitWithoutSaving => "Exit Without Saving",
        Msg::DialogButtonDiscardAndCloseTabs => "Discard All and Close",
        Msg::DialogButtonKeepOpen => "Keep Open",
        Msg::DialogButtonDownloadAndInstall => "Download and Install",
        Msg::DialogButtonDownloadUpdate => "Download Update",
        Msg::DialogButtonDownloadManually => "Download Manually",
        Msg::DialogButtonLater => "Later",

        Msg::DialogAboutTitle => "About Markion",
        Msg::DialogMarkdownReferenceTitle => "Markdown Reference",
        Msg::DialogMarkdownReferenceTutorial => "Kenhuang Markdown Tutorial",
        Msg::DialogAboutVersion => "Version: {0}",
        Msg::DialogAboutDescription => "A local-first Markdown editor built with Rust and GPUI.",
        Msg::DialogAboutProjectWebsite => "Project website",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => {
            "If Markion helps you, please give it a Star on GitHub. Thank you!"
        }
        Msg::DialogAboutStarLink => "Star on GitHub",
        Msg::DialogUpToDateTitle => "Up to Date",
        Msg::DialogUpToDateDetail => "You are running the latest version of Markion.",
        Msg::DialogUpdateAvailableTitle => "Update Available",
        Msg::DialogUpdateAvailableDetail => "Markion {0} is available.",
        Msg::DialogUpdateCheckFailedTitle => "Update Check Failed",
        Msg::DialogUpdateCheckFailedDetail => {
            "Could not check for updates:

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "Save changes before updating",
        Msg::DialogUpdateSaveFirstDetail => {
            "Save all open documents, then check for updates again."
        }
        Msg::DialogUpdateInstallFailedTitle => "Automatic Update Failed",
        Msg::DialogUpdateInstallFailedDetail => {
            "Markion could not download, verify, or start the update:

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "Update Installed",
        Msg::DialogUpdateInstalledRestartDetail => {
            "The update is installed. Restart Markion to start using the new version."
        }
        Msg::DialogShortcutsTitle => "Keyboard Shortcuts",
        Msg::DialogPreferencesTitle => "Preferences",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_EN,
        Msg::DialogRestoreTitle => "Restore unsaved document?",
        Msg::DialogRestoreDetail => "Markion found an unsaved recovery file:\n{0}",
        Msg::DialogDiscardTitle => "Discard unsaved changes?",
        Msg::DialogDiscardNewDetail => "Create a new document without saving the current changes.",
        Msg::DialogDiscardOpenDetail => "Open another document without saving the current changes.",
        Msg::DialogDiscardOpenTreeDetail => "Open {0} without saving current changes.",
        Msg::DialogExitTitle => "Save changes before exiting?",
        Msg::DialogExitDetail => "You have unsaved changes in {0} document(s).",
        Msg::DialogCloseUnsavedTitle => "Save changes to {0}?",
        Msg::DialogCloseUnsavedDetail => "Your changes will be lost if you don't save.",
        Msg::DialogCloseTabsDirtyTitle => "Unsaved tabs kept open",
        Msg::DialogCloseTabsDirtyDetail => {
            "{0} tab(s) with unsaved changes were kept open. Save and close them individually, or discard all of their changes now."
        }
        Msg::DialogDeleteTitle => "Delete selected file tree entry?",
        Msg::DialogDeleteDetail => "Delete {0} from disk.",
        Msg::DialogDeleteFolderRecursiveTitle => "Delete folder and all contents?",
        Msg::DialogDeleteFolderRecursiveDetail => {
            "The folder {0} and everything inside it will be permanently removed."
        }
        Msg::DialogResetTitle => "Reset preferences?",
        Msg::DialogResetDetail => {
            "Theme, focus mode, typewriter mode, code line-number, preview width, and sidebar settings will return to defaults."
        }
        Msg::PromptOpenMarkdown => "Open document or image",
        Msg::PromptOpenFolder => "Open Folder",
        Msg::FileTypeMarkdown => "Markdown document",
        Msg::FileTypeStyledHtml => "HTML document",
        Msg::FileTypePlainHtml => "Plain HTML document",
        Msg::FileTypePdf => "PDF document",
        Msg::FileTypeLatex => "LaTeX document",
        Msg::FileTypeDocx => "Word document (DOCX)",
        Msg::FileTypePng => "PNG image",
        Msg::FileTypeJpeg => "JPEG image",
        Msg::ItemImportDocx => "Import Word (.docx)",
        Msg::ItemCancelDocxImport => "Cancel Word Import",
        Msg::PromptImportDocx => "Import Word Document",
        Msg::ItemImportDocument => "Import Document (.html / .odt / .epub)…",
        Msg::PromptImportDocument => "Import HTML, ODT, or EPUB Document",
        Msg::FileTypeImportableDocument => "Importable documents (HTML, ODT, EPUB)",
        Msg::StatusDocImportReading => "Importing document…",
        Msg::StatusDocImportFailed => "Import failed: {0}",
        Msg::StatusDocImportEmpty => "No convertible text found in document",
        Msg::PromptSaveImportedMarkdown => "Save Imported Markdown",
        Msg::StatusDocxImportReading => "Converting Word document…",
        Msg::StatusDocxImportCanceled => "Word import canceled",
        Msg::StatusDocxImportFailed => "Word import failed: {0}",
        Msg::StatusDocxImportSaving => "Saving imported document…",
        Msg::StatusDocxImportSavedOpenFailed => {
            "Imported file was saved at {0}, but could not be opened: {1}"
        }
        Msg::StatusDocxImportSavedWithRemnants => {
            "Imported file saved at {0}; temporary files need cleanup: {1}"
        }
        Msg::StatusDocxImportDestinationOpen => "The selected destination is already open: {0}",
        Msg::DocxErrorRead => "Could not read the selected file: {0}",
        Msg::DocxErrorSourceTooLarge => "The DOCX exceeds the 20 MiB source limit",
        Msg::DocxErrorMacroEnabled => "Macro-enabled Word documents are not supported",
        Msg::DocxErrorEncrypted => "Encrypted Word documents are not supported",
        Msg::DocxErrorLimitExceeded => "The document exceeds a safe import limit",
        Msg::DocxErrorDeadline => "The Word conversion exceeded its time limit",
        Msg::DocxErrorEmpty => "No recoverable document content was found",
        Msg::DocxErrorInvalidDocument => "The selected file is not a valid supported DOCX document",
        Msg::DialogDocxImportTitle => "Word import report",
        Msg::DialogDocxImportSummary => {
            "Converted {0} paragraphs, {1} tables, {2} images, and {3} footnotes.\nDiagnostics: {4} notes, {5} formatting changes, {6} possible content losses.\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "Save as Markdown",
        Msg::DialogButtonOpenImportedDraft => "Open as Draft",
        Msg::DocxImportDraftTooLarge => {
            "The embedded images exceed the draft size limit. Save as Markdown to keep the images in a separate folder."
        }
        Msg::DialogButtonContinueImport => "Continue with Content Loss",
        Msg::DiagnosticInfo => "Note",
        Msg::DiagnosticFormattingLoss => "Formatting change",
        Msg::DiagnosticContentLoss => "Possible content loss",
        Msg::DocxDiagLayoutNormalized => "Page layout was normalized for Markdown",
        Msg::DocxDiagHeadingDepthReduced => "Heading depth was reduced",
        Msg::DocxDiagNumberingNormalized => "List numbering was normalized",
        Msg::DocxDiagUnsafeHyperlink => "An unsafe hyperlink was omitted",
        Msg::DocxDiagMissingBookmark => "A bookmark target was missing",
        Msg::DocxDiagMergedTableHtml => "A merged table was preserved as HTML",
        Msg::DocxDiagComplexTableSimplified => "A complex table was simplified",
        Msg::DocxDiagFloatingImageNormalized => "A floating image was converted to an inline image",
        Msg::DocxDiagMissingImage => "An image was missing",
        Msg::DocxDiagUnsupportedImage => "An image format was unsupported",
        Msg::DocxDiagUnsupportedEquation => "An equation could not be represented",
        Msg::DocxDiagRevisionsAccepted => "Tracked changes were imported as the accepted view",
        Msg::DocxDiagAmbiguousRevision => "A tracked change was ambiguous",
        Msg::DocxDiagUnsupportedContent => "Unsupported document content was omitted",
        Msg::DocxDiagExternalResourceBlocked => "An external resource was blocked",
        Msg::DocxDiagFieldResultPreserved => "A field result was preserved as visible text",

        Msg::SummaryFilesUnit => "files",
        Msg::SummaryMatchesUnit => "matches",

        Msg::FileTreeFilterPlaceholder => "Filter files",
        Msg::FileTreeFilterActive => "Filter: {0}",
        Msg::FileTreeWorkspaceFallback => "Workspace",
        Msg::FileTreeMoreHidden => "... {0} more (filter to narrow)",
        Msg::FileTreeEmptyState => "Open a Markdown or text file to see it listed here.",
        Msg::FileTreeRecentWorkspaces => "Recent folders",
        Msg::FileTreeContextOpen => "Open",
        Msg::FileTreeContextOpenInNewTab => "Open in New Tab",
        Msg::FileTreeContextCreateFile => "New File",
        Msg::FileTreeContextCreateFolder => "New Folder",
        Msg::FileTreeContextRename => "Rename",
        Msg::FileTreeContextDuplicate => "Duplicate",
        Msg::FileTreeDuplicateMarker => "copy",
        Msg::FileTreeContextDelete => "Delete",
        Msg::FileTreeContextShowInFileManager => "Show in System File Manager",
        Msg::FileTreeContextCopyPath => "Copy Path",
        Msg::FileTreeContextCopyRelativePath => "Copy Relative Path",
        Msg::FileTreeContextRefresh => "Refresh",
        Msg::FileTreeContextFilterFiles => "Filter Files",
        Msg::FileTreeNamePromptLabel => "Name",
        Msg::StatusNamingEntry => "Type a name and press Enter (Esc to cancel)",
        Msg::StatusNameRequired => "Name cannot be empty",

        Msg::PrefOn => "on",
        Msg::PrefOff => "off",
        Msg::PrefSidebarHidden => "hidden",
        Msg::CustomThemeLabel => "{0} (custom)",

        Msg::PrefPanelTitle => "Preferences",
        Msg::PrefPanelThemeSection => "Theme",
        Msg::PrefPanelFollowSystemAppearance => "Follow system appearance",
        Msg::PrefPanelSystemLightTheme => "Light theme",
        Msg::PrefPanelSystemDarkTheme => "Dark theme",
        Msg::PrefPanelLanguageSection => "Language",
        Msg::PrefPanelOtherSection => "Other",
        Msg::PrefPanelStartupSection => "Startup",
        Msg::PrefPanelStartupRestore => "Restore previous session",
        Msg::PrefPanelStartupBlank => "Blank document",
        Msg::PrefPanelStartupFile => "Open a specific file…",
        Msg::PrefPanelStartupFolder => "Open a specific folder…",
        Msg::PrefPanelStartupHint => "Changes apply the next time you start Markion.",
        Msg::StatusConfiguredStartupUnavailable => {
            "Startup path unavailable. Check the selection in Preferences → General."
        }
        Msg::QuickOpen => "Quick Open",
        Msg::QuickCommands => "Commands",
        Msg::QuickHeadings => "Headings",
        Msg::QuickNoMatches => "No matches",
        Msg::QuickPin => "Pin current workspace",
        Msg::QuickUnpin => "Unpin workspace",
        Msg::QuickPinned => "Pinned",
        Msg::RememberReading => "Remember reading positions",
        Msg::ForgetReading => "Forget reading positions",
        Msg::ReturnToPlace => "Go back",
        Msg::LongForm => "Long-form writing",
        Msg::Measure => "Line width",
        Msg::OriginalWidth => "Standard width",
        Msg::TryStyle => "Try preset",
        Msg::WritingSample => {
            "At dawn, the first train crosses the river. 清晨的阳光落在车窗上，对岸的街道渐渐热闹起来。\nMorning notes · 07:30"
        }
        Msg::Immersive => "Immersive Writing",
        Msg::ExitImmersive => "Exit writing mode",
        Msg::FindPreference => "Search settings",
        Msg::NoPreference => "No matching settings",
        Msg::PrefPanelTypographySection => "Document typography",
        Msg::PrefPanelAutoSaveSection => "Auto-save",
        Msg::PrefPanelGitSection => "Backup and Sync",
        Msg::PrefPanelGitBackgroundCheck => "Check current workspace for updates in background",
        Msg::PrefPanelSilentSave => "Auto-save to file",
        Msg::PrefPanelAutoSaveDelay => "Idle delay",
        Msg::PrefPanelEditorFontSize => "Source font size",
        Msg::PrefPanelRenderedFontSize => "Reading font size",
        Msg::PrefPanelParagraphSpacing => "Paragraph spacing",
        Msg::PrefPanelEditorFontFamily => "Source font family",
        Msg::PrefPanelRenderedFontFamily => "Reading font family",
        Msg::PrefPanelCodeFontFamily => "Code font family",
        Msg::PrefPanelFontFollowTheme => "Follow theme ({0})",
        Msg::PrefPanelFontFollowThemeAction => "Follow theme",
        Msg::PrefPanelFontChangeAction => "Change…",
        Msg::PrefPanelFontNotInstalled => {
            "Not installed on this machine; a fallback font will be used"
        }
        Msg::StatusFontFamilyApplied => "{0}: {1}",
        Msg::StatusFontFamilyFollowTheme => "{0} follows the theme",
        Msg::PrefPanelFocusMode => "Focus mode",
        Msg::PrefPanelTypewriterMode => "Typewriter mode",
        Msg::PrefPanelCodeLineNumbers => "Code line numbers",
        Msg::PrefCompactSpacing => "Compact spacing",
        Msg::PrefVisualSourceLines => "Visual Edit source lines",
        Msg::PrefReadOutlineFollow => "Follow scrolling in Read outline",
        Msg::StatusReadingUnits => "Prose {0} · CJK characters and words, excluding code blocks",
        Msg::StatusSourceCounts => "Source text · {0}",
        Msg::PrefPanelCodeSection => "Code blocks",
        Msg::PrefPanelCodeTheme => "Code highlight theme",
        Msg::PrefPanelCodeThemeLight => "Light",
        Msg::PrefPanelCodeThemeDark => "Dark",
        Msg::PrefPanelCodeWrap => "Wrap long lines",
        Msg::PrefPanelVisualCodeFolding => "Allow code folding in Visual Edit",
        Msg::PrefPanelCodeFontSize => "Code font size",
        Msg::PrefPanelCodeFontFollowReading => "Follow reading size",
        Msg::PrefPanelPreviewAdaptiveWidth => "Preview adaptive width",
        Msg::PrefPanelSyncScroll => "Sync scroll",
        Msg::PrefPanelShowHiddenFiles => "Show hidden files",
        Msg::PrefPanelShowCodeFiles => "Show code files",
        Msg::EditorPlaceholderSource => "Start typing...",
        Msg::PrefPanelStableVisualInline => "Keep inline syntax hidden",
        Msg::VisualInlineEditLink => "Edit link",
        Msg::VisualInlineEditFormula => "Edit formula",
        Msg::VisualInlineFormulaLabel => "Formula",
        Msg::VisualInlineEditSource => "Edit source",
        Msg::VisualInlineSourceLabel => "Source",
        Msg::PrefPanelOpenInCurrentTab => "Open documents in current tab",
        Msg::PrefPanelSingleInstance => "Single-instance behavior",
        Msg::PrefPanelMarkdownAutoPair => "Markdown auto-pair",
        Msg::PrefPanelSlashCommands => "Show quick commands when typing /",
        Msg::PrefPanelSelectionToolbar => "Show formatting toolbar on text selection",
        Msg::PrefPanelPunctuationAdjacentBold => "Bold with punctuation (no space)",
        Msg::PrefPanelSidebar => "Sidebar",
        Msg::PrefPanelOutlinePosition => "Outline position",
        Msg::PrefPanelOutlineLeft => "Left",
        Msg::PrefPanelOutlineRight => "Right",
        Msg::PrefPanelHeadingMenu => "Heading menu",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "Close",
        Msg::PrefPanelTabGeneral => "General",
        Msg::PrefPanelTabAppearance => "Appearance",
        Msg::PrefPanelTabShortcuts => "Shortcuts",
        Msg::PrefPanelTabExport => "Export",
        Msg::PrefExportEngineSection => "Export engine",
        Msg::PrefExportBackendBuiltin => "Built-in writer (default)",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "Checking pandoc availability…",
        Msg::PrefExportPandocFound => "pandoc found on this system",
        Msg::PrefExportPandocMissing => {
            "pandoc not found — exports fall back to the built-in writer"
        }
        Msg::PrefExportPandocSection => "Pandoc options",
        Msg::PrefExportPandocPath => "Pandoc program path",
        Msg::PrefExportPandocPathAuto => "Auto (system PATH)",
        Msg::PrefExportReferenceDoc => "Word reference template",
        Msg::PrefExportReferenceDocBundled => "Bundled template",
        Msg::PrefExportBrowseAction => "Browse…",
        Msg::PrefExportResetAction => "Reset",
        Msg::PrefExportPdfEngine => "PDF engine",
        Msg::PrefExportDocxSection => "Word (DOCX)",
        Msg::PrefExportDocxPageSize => "Page size",
        Msg::PrefExportDocxToc => "Table of contents (pandoc)",
        Msg::PrefExportDocxImages => "Images",
        Msg::PrefExportDocxImagesEmbed => "Embed images",
        Msg::PrefExportDocxImagesText => "Export images as text",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "Page size",
        Msg::PrefExportPdfMargin => "Page margin (mm)",
        Msg::PrefExportPdfToc => "Table of contents",
        Msg::PrefExportPdfPageNumbers => "Page numbers",
        Msg::PrefExportPickPandocTitle => "Choose the pandoc program",
        Msg::PrefExportPickReferenceTitle => "Choose a Word reference template",
        Msg::PrefExportPickReferenceFilter => "Word document",
        Msg::StatusExportBackendBuiltin => "PDF/Word export uses the built-in writer",
        Msg::StatusExportBackendPandoc => "PDF/Word export uses pandoc",
        Msg::StatusExportPandocPathReset => "Pandoc path reset to the system PATH",
        Msg::StatusExportPandocPathSet => "Pandoc program path set to {0}",
        Msg::StatusExportReferenceDocSet => "Word reference template set to {0}",
        Msg::StatusExportReferenceDocReset => {
            "Word reference template reset to the bundled default"
        }
        Msg::ShortcutCapturePrompt => "Press keys… (Esc cancels)",
        Msg::ShortcutErrorNotAssignable => {
            "That key cannot be assigned. Add a modifier or use F1–F12."
        }
        Msg::ShortcutErrorConflict => "Already used by {0}",
        Msg::ShortcutResetAction => "Reset",
        Msg::StatusShortcutUpdated => "Shortcut set to {0}",
        Msg::StatusShortcutReset => "Shortcut restored to default",
        Msg::DiagramLoading => "Rendering diagram…",
        Msg::DiagramZoomHint => "Click to enlarge",
        Msg::DiagramUnsupported => "This diagram format is not supported.",
        Msg::DiagramInputTooLarge => "The diagram source exceeds the size limit.",
        Msg::DiagramInvalidSource => "The diagram source is invalid.",
        Msg::DiagramUnsafeOutput => "The diagram output was blocked for safety.",
        Msg::DiagramRenderFailed => "Diagram rendering failed.",
        Msg::MathRendering => "Rendering formula…",
        Msg::MathInvalid => "The formula is invalid.",
        Msg::MathTooLarge => "The formula exceeds the rendering size limit.",
        Msg::MathUnsupported => "The formula uses unsupported notation or glyphs.",
        Msg::MathRenderFailed => "Formula rendering failed.",
        Msg::EditSource => "Edit source",
        Msg::TitleModified => "Modified",
        Msg::TitleSaved => "Saved",
        Msg::StatusSavedLocally => "Saved locally",
        Msg::TooltipMinimizeWindow => "Minimize",
        Msg::TooltipMaximizeWindow => "Maximize",
        Msg::TooltipRestoreWindow => "Restore",
        Msg::TooltipCloseWindow => "Close",
    }
}

// Preferences summary body. Placeholders:
//   {0}=theme {1}=focus {2}=typewriter {3}=line numbers
//   {4}=preview adaptive width {5}=sidebar {6}=source font size
//   {7}=reading font size {8}=paragraph spacing {9}=prefs path
//   {10}=themes dir {11}=custom theme count
const PREFERENCES_DETAIL_EN: &str = "Theme: {0}\nFocus mode: {1}\nTypewriter mode: {2}\nCode line numbers: {3}\nPreview adaptive width: {4}\nSidebar: {5}\nSource font size: {6}\nReading font size: {7}\nParagraph spacing: {8}\nAuto-save to file: {12}\nAuto-save delay: {13}s\n\nPreferences: {9}\nCustom themes: {10}\nInstalled custom themes: {11}\nLine spacing: {14}%";

// ---------------------------------------------------------------------------
// Japanese
// ---------------------------------------------------------------------------

fn ja(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "アップデート",
        Msg::PrefPanelAutomaticUpdateDownloads => "アップデートを自動ダウンロード",
        Msg::PrefPanelUpdateCheckHint => {
            "5 時間ごとに確認します。ダウンロード後、再起動する前に確認します。"
        }
        Msg::PrefPanelManualUpdateHint => {
            "5 時間ごとに確認します。この環境ではブラウザーから手動でダウンロードします。"
        }
        Msg::StatusUpdateReady => "Markion {0} の準備完了 — 再起動して更新",
        Msg::StatusUpdateInstalling => "アップデートをインストール中…",
        Msg::DialogUpdateReadyTitle => "アップデートの準備完了",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} のダウンロードと検証が完了しました。今すぐ再起動してインストールするか、作業を続けて後で更新できます。"
        }
        Msg::DialogButtonRestartAndUpdate => "再起動して更新",

        Msg::PrefPanelLineSpacing => "行間（100% = 標準）",
        Msg::StatusLineSpacing => "行間: {0}",
        Msg::MenuFile => "ファイル",
        Msg::MenuEdit => "編集",
        Msg::MenuView => "表示",
        Msg::MenuParagraph => "段落",
        Msg::CompactApplicationMenu => "アプリケーションメニュー",
        Msg::CompactAllMenus => "すべてのメニュー",
        Msg::PrefPanelCompactInterface => "コンパクト表示",
        Msg::PrefPanelInterfaceZoom => "インターフェースの拡大率",
        Msg::PrefPanelCompactTranslucency => "半透明のインターフェース",
        Msg::CompactShowSidebar => "サイドバーを表示",
        Msg::CompactHideSidebar => "サイドバーを隠す",
        Msg::MenuFormat => "書式",
        Msg::MenuExport => "エクスポート",
        Msg::MenuRepository => "バックアップと同期",
        Msg::MenuHelp => "ヘルプ",

        Msg::ItemNew => "新規作成",
        Msg::ItemOpen => "開く",
        Msg::ItemOpenFolder => "フォルダーを開く",
        Msg::ItemOpenRecent => "最近使ったファイル",
        Msg::ItemOpenRecentEmpty => "（最近のファイルなし）",
        Msg::ItemClearRecentFiles => "最近使ったファイルをクリア",
        Msg::ItemSave => "保存",
        Msg::ItemSaveAs => "名前を付けて保存",
        Msg::ItemSaveToPath => "パスを指定して別名で保存…",
        Msg::MacSavePathHint => {
            "ファイル名を含むフルパスを入力してください。~/ で始まるパスも使用できます。既存ファイルは上書きしません。"
        }
        Msg::MacSavePathInvalid => "ファイル名を確認し、既存のフォルダを指定してください。",
        Msg::ItemGitSyncSetup => "バックアップと同期をオンにする",
        Msg::ItemGitSyncNow => "今すぐ同期",
        Msg::ItemGitResolveConflict => "ノートの版を選択",
        Msg::ItemNewTab => "新しいタブ",
        Msg::ItemOpenInNewTab => "新しいタブで開く",
        Msg::ItemCloseTab => "タブを閉じる",
        Msg::ItemNextTab => "次のタブ",
        Msg::ItemPrevTab => "前のタブ",
        Msg::ItemExit => "終了",

        Msg::ItemUndo => "元に戻す",
        Msg::ItemRedo => "やり直す",
        Msg::ItemCopy => "コピー",
        Msg::ItemCut => "切り取り",
        Msg::ItemPaste => "貼り付け",
        Msg::ItemPastePlain => "プレーンテキストとして貼り付け",
        Msg::ItemSelectAll => "すべて選択",
        Msg::ItemPreviewCopyPlain => "プレーンテキストとしてコピー",
        Msg::ItemPreviewCopyMarkdown => "Markdownとしてコピー",
        Msg::ItemPreviewCopyHtml => "HTMLとしてコピー",
        Msg::ItemPreviewSelectAll => "すべて選択",
        Msg::ItemPreviewCopyLinkAddress => "リンクアドレスをコピー",
        Msg::ItemCopyCode => "コピー",
        Msg::ItemTabClose => "タブを閉じる",
        Msg::ItemTabCloseOthers => "他のタブを閉じる",
        Msg::ItemTabCloseToTheRight => "右側のタブを閉じる",
        Msg::ItemTabRename => "名前を変更",
        Msg::ItemTabCopyPath => "ファイルパスをコピー",
        Msg::ItemTabRevealInFileManager => "ファイルマネージャーで表示",

        Msg::ItemToggleView => "表示モード切替",
        Msg::ItemSourceSplitPreview => "ソース/分割プレビュー",
        Msg::ItemVisualEditMode => "ビジュアル編集モード",
        Msg::ItemReadMode => "閲覧モード",
        Msg::ItemToggleSidebar => "サイドバー切替",
        Msg::ItemFiles => "ファイル",
        Msg::ItemOutline => "アウトライン",
        Msg::ItemFocusMode => "集中モード",
        Msg::ItemTypewriterMode => "タイプライターモード",
        Msg::ItemCodeLineNumbers => "コード行番号",
        Msg::ItemFind => "検索",
        Msg::ItemReplace => "置換",
        Msg::ItemFindNext => "次を検索",
        Msg::ItemFindPrevious => "前を検索",
        Msg::ItemCycleTheme => "テーマ切替",
        Msg::ItemLanguage => "言語",

        Msg::ItemBold => "太字",
        Msg::ItemItalic => "斜体",
        Msg::ItemInlineCode => "インラインコード",
        Msg::ItemStrikethrough => "取り消し線",
        Msg::ItemUnderline => "下線",
        Msg::ItemInlineMath => "インライン数式",
        Msg::ItemSuperscript => "上付き文字",
        Msg::ItemSubscript => "下付き文字",
        Msg::ItemClearFormatting => "書式をクリア",
        Msg::ShowOutlinePane => "アウトラインを表示",
        Msg::HideOutlinePane => "アウトラインを隠す",
        Msg::ContextTableRow => "行",
        Msg::ContextTableColumn => "列",
        Msg::ItemLink => "リンク",
        Msg::ItemImage => "画像",
        Msg::ItemParagraph => "段落",
        Msg::ItemH1 => "H1",
        Msg::ItemH2 => "H2",
        Msg::ItemH3 => "H3",
        Msg::ItemH4 => "H4",
        Msg::ItemH5 => "H5",
        Msg::ItemH6 => "H6",
        Msg::ItemBullets => "箇条書き",
        Msg::ItemNumbers => "番号付きリスト",
        Msg::ItemTask => "タスク",
        Msg::ItemQuote => "引用",
        Msg::ItemCodeFence => "コードブロック",
        Msg::ItemFormatTable => "表の整形",
        Msg::ItemAddTableRow => "行を追加",
        Msg::ItemDeleteTableRow => "行を削除",
        Msg::ItemMoveRowUp => "行を上へ移動",
        Msg::ItemMoveRowDown => "行を下へ移動",
        Msg::ItemAddTableColumn => "列を追加",
        Msg::ItemDeleteTableColumn => "列を削除",

        Msg::ItemExportMarkdown => "Markdown出力",
        Msg::ItemExportHtml => "HTML出力",
        Msg::ItemExportPlainHtml => "プレーンHTML出力",
        Msg::ItemExportPdf => "PDF出力",
        Msg::ItemExportLatex => "LaTeX出力",
        Msg::ItemExportDocx => "DOCX出力",
        Msg::ItemExportPng => "PNG出力",
        Msg::ItemExportJpeg => "JPEG出力",
        Msg::ItemPublishWechat => "公開とエクスポート（MarkNice）",
        Msg::ItemOrganizeLocalImages => "ローカル画像を整理…",

        Msg::ItemPreferences => "設定",
        Msg::ItemResetPreferences => "設定をリセット",
        Msg::ItemKeyboardShortcuts => "キーボードショートカット",
        Msg::ItemAboutMarkion => "Markionについて",
        Msg::ItemCheckForUpdates => "更新を確認…",
        Msg::ItemMarkdownReference => "Markdownリファレンス",
        Msg::ItemReportIssue => "問題を報告",
        Msg::ItemOnlineDocs => "オンラインドキュメント",
        Msg::EmptyDraftPrompt => "ここに入力…",
        Msg::ItemExamplesTemplates => "サンプルとテンプレート",
        Msg::ExamplesGalleryGuides => "ガイド",
        Msg::ExamplesGalleryTemplates => "テンプレート",
        Msg::ExamplesGalleryClose => "閉じる",
        Msg::StatusExamplesMissing => {
            "サンプルが見つかりません。Markion を再インストールして assets/examples を復元してください。"
        }

        Msg::LabelEditor => "エディタ",
        Msg::LabelPreview => "プレビュー",
        Msg::LabelFiles => "ファイル",
        Msg::LabelOutline => "アウトライン",
        Msg::LabelTable => "表",
        Msg::LabelYaml => "YAML",
        Msg::VisualTableDeleteTable => "表削除",
        Msg::LabelImageAlt => "代替テキスト",
        Msg::LabelImageDestination => "URL",
        Msg::LabelImageTitle => "タイトル",
        Msg::CodeLanguage => "言語",
        Msg::CodePlainText => "プレーンテキスト",
        Msg::CodeLanguageHint => "言語を検索または入力",
        Msg::CodeUseLanguage => "「{0}」を使用",

        Msg::SearchFind => "検索",
        Msg::SearchReplace => "置換",
        Msg::SearchPrev => "前へ",
        Msg::SearchNext => "次へ",
        Msg::SearchAll => "すべて",
        Msg::SearchLiteral => "テキスト",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "閉じる",
        Msg::SearchMoveGrip => "ドラッグで移動・ダブルクリックで元の位置へ",
        Msg::SearchMatchCase => "大文字と小文字を区別",
        Msg::SearchUseRegex => "正規表現",
        Msg::SearchReplaceCurrent => "置換",
        Msg::SearchReplaceAll => "すべて置換",
        Msg::SearchUpdating => "結果を更新中…",
        Msg::SearchInvalidRegex => "無効な正規表現: {0}",
        Msg::SearchReadReplaceUnavailable => {
            "閲覧モードでは表示テキストを検索します。置換は利用できません。"
        }
        Msg::StatusCaseSensitiveFind => "大文字と小文字を区別して検索",
        Msg::StatusCaseInsensitiveFind => "大文字と小文字を区別せず検索",

        Msg::StatusReady => "準備完了",
        Msg::StatusContextBranch => "ブランチ {0}",
        Msg::DialogOrganizeImagesTitle => "ローカル画像をアセットフォルダーにコピーしますか？",
        Msg::DialogOrganizeImagesDetail => {
            "プレビュー範囲外のローカル画像 {0} 枚を文書のアセットフォルダーにコピーし、リンクを書き換えます。"
        }
        Msg::DialogButtonOrganize => "整理",
        Msg::StatusOrganizeCompleted => "ローカル画像 {0} 枚を整理しました。文書は未保存です。",
        Msg::StatusOrganizePartial => {
            "ローカル画像 {0} 枚を整理しました。{1} 枚はコピーできませんでした。"
        }
        Msg::StatusContextCharacters => "文字 {0}",
        Msg::StatusContextWords => "単語 {0}",
        Msg::StatusContextLineColumn => "行 {0}、列 {1}",
        Msg::StatusRecoveryAvailable => "復元可能なデータがあります",
        Msg::StatusRecoveredDocument => "未保存の文書を復元しました",
        Msg::StatusRecoveryDiscarded => "復元データを破棄しました",
        Msg::StatusWaitingFileTreeConfirm => "ファイルツリーの確認待ち...",
        Msg::StatusOpenCanceled => "開くをキャンセルしました",
        Msg::StatusOpenFolderCanceled => "フォルダーを開く操作をキャンセルしました",
        Msg::StatusJumpedToHeading => "見出しにジャンプしました",
        Msg::StatusNewDocument => "新規文書",
        Msg::StatusOpening => "開いています...",
        Msg::StatusImageLoading => "画像を読み込んでいます…",
        Msg::StatusImageActionUnavailable => "画像タブではこの操作を使用できません",
        Msg::StatusUnsupportedFile => "対応していないファイル形式です: {0}",
        Msg::StatusImageUnavailable => "画像を表示できません: {0}（{1}）",
        Msg::StatusOpeningFolder => "フォルダーを開いています...",
        Msg::StatusChoosingSaveLocation => "保存先を選択してください。Esc でキャンセルできます。",
        Msg::MacSaveLocationHint => "⇧⌘G でフォルダに移動 · Esc でキャンセル",
        Msg::StatusEditMode => "ソースモード",
        Msg::StatusVisualEditMode => "ビジュアル編集モード",
        Msg::StatusSplitPreviewMode => "分割プレビューモード",
        Msg::StatusReadMode => "閲覧モード",
        Msg::StatusSidebarShown => "サイドバーを表示しました",
        Msg::StatusSidebarHidden => "サイドバーを非表示にしました",
        Msg::StatusOutlineShown => "アウトラインを表示しました",
        Msg::StatusOutlineHidden => "アウトラインを非表示にしました",
        Msg::StatusFileTreeShown => "ファイルツリーを表示しました",
        Msg::StatusFileTreeHidden => "ファイルツリーを非表示にしました",
        Msg::StatusFilteringFiles => "ファイルを絞り込み中",
        Msg::StatusFileTreeRefreshed => "ファイルツリーを更新しました",
        Msg::StatusFileTreeDuplicated => "{0} の複製を作成しました",
        Msg::StatusFileTreeDuplicateFailed => "複製を作成できませんでした: {0}",
        Msg::StatusSelectTreeEntryFirst => "先にファイルツリーの項目を選択してください",
        Msg::StatusSaveBeforeRename => "名前を変更する前にアクティブな文書を保存してください",
        Msg::StatusSaveBeforeMove => "移動する前に、対象ファイルの未保存の変更を保存してください",
        Msg::StatusWaitingDeleteConfirm => "削除の確認待ち...",
        Msg::StatusDeleteCanceled => "削除をキャンセルしました",
        Msg::StatusAboutMarkion => "Markionについて",
        Msg::StatusMarkdownReference => "Markdownリファレンス",
        Msg::StatusUpdateChecking => "更新を確認しています…",
        Msg::StatusUpdateUpToDate => "Markion は最新です",
        Msg::StatusUpdateAvailable => "更新があります: {0}",
        Msg::StatusUpdateCheckFailed => "更新確認に失敗しました: {0}",
        Msg::StatusUpdateDownloading => "Markion {0} をダウンロードして検証しています…",
        Msg::StatusUpdateInstallFailed => "自動更新に失敗しました: {0}",
        Msg::StatusUpdateInstalledRestart => {
            "更新をインストールしました。Markion を再起動すると完了します"
        }
        Msg::StatusKeyboardShortcuts => "キーボードショートカット",
        Msg::StatusUndo => "元に戻す",
        Msg::StatusNothingToUndo => "元に戻す操作はありません",
        Msg::StatusRedo => "やり直す",
        Msg::StatusNothingToRedo => "やり直す操作はありません",
        Msg::StatusNoFormattingChange => "書式の変更はありません",
        Msg::StatusNoTableAtCursor => "カーソル位置に表がありません",
        Msg::StatusTableAlreadyFormatted => "表は既に整形されています",
        Msg::StatusWaitingConfirm => "確認待ち...",
        Msg::StatusCanceled => "キャンセルしました",
        Msg::StatusExitingMarkion => "Markionを終了しています",
        Msg::StatusWaitingExitConfirm => "終了の確認待ち...",
        Msg::StatusExitCanceled => "終了をキャンセルしました",
        Msg::StatusWaitingQuitConfirm => "終了の確認待ち...",
        Msg::StatusEditingFindQuery => "検索クエリを編集中",
        Msg::StatusEditingReplacement => "置換テキストを編集中",
        Msg::StatusEditing => "編集中",
        Msg::StatusIndentedSelection => "選択範囲をインデントしました",
        Msg::StatusOutdentedSelection => "選択範囲のインデントを解除しました",
        Msg::StatusNothingToIndent => "インデントする項目がありません",
        Msg::StatusNothingToOutdent => "インデント解除する項目がありません",
        Msg::StatusNoEdit => "編集操作がありません",
        Msg::StatusClipboardEmpty => "クリップボードが空です",
        Msg::StatusCopiedSelection => "選択範囲をコピーしました",
        Msg::StatusCopiedPreviewPlain => "選択範囲をプレーンテキストとしてコピーしました",
        Msg::StatusCopiedPreviewMarkdown => "選択範囲をMarkdownとしてコピーしました",
        Msg::StatusCopiedPreviewHtml => "選択範囲をHTMLとしてコピーしました",
        Msg::StatusCopiedLinkAddress => "リンクアドレスをコピーしました",
        Msg::StatusCodeCopied => "コードをコピーしました",
        Msg::StatusPreviewSelectedAll => "プレビューのテキストをすべて選択しました",
        Msg::StatusNothingToCopy => "コピーする項目が選択されていません",
        Msg::StatusCutSelection => "選択範囲を切り取りました",
        Msg::StatusNothingToCut => "切り取る項目が選択されていません",
        Msg::StatusComposing => "入力中",
        Msg::StatusSelectedTreeEntry => "ファイルツリーの項目を選択しました",
        Msg::StatusNoMatchSelected => "一致する項目が選択されていません",
        Msg::StatusReplacedCurrent => "現在の一致を置換しました",
        Msg::StatusNoMatchesToReplace => "置換する一致がありません",
        Msg::StatusFindQueryEmpty => "検索クエリが空です",
        Msg::StatusNoMatches => "一致するものはありません",

        Msg::StatusFmtBold => "太字",
        Msg::StatusFmtItalic => "斜体",
        Msg::StatusFmtInlineCode => "インラインコード",
        Msg::StatusFmtLink => "リンクを挿入",
        Msg::StatusFmtImage => "画像を挿入",
        Msg::StatusFmtParagraph => "段落",
        Msg::StatusFmtHeading => "見出し {0}",
        Msg::StatusFmtBulletedList => "箇条書きリスト",
        Msg::StatusFmtNumberedList => "番号付きリスト",
        Msg::StatusFmtTaskList => "タスクリスト",
        Msg::StatusFmtBlockQuote => "引用ブロック",
        Msg::StatusFmtCodeBlock => "コードブロック",
        Msg::StatusFmtFormatTable => "表を整形",
        Msg::StatusFmtAddRow => "表の行を追加",
        Msg::StatusFmtDeleteRow => "表の行を削除",
        Msg::StatusFmtMoveRowUp => "表の行を上へ移動",
        Msg::StatusFmtMoveRowDown => "表の行を下へ移動",
        Msg::StatusFmtAddColumn => "表の列を追加",
        Msg::StatusFmtDeleteColumn => "表の列を削除",
        Msg::StatusFocusModeOn => "集中モード オン",
        Msg::StatusFocusModeOff => "集中モード オフ",
        Msg::StatusTypewriterModeOn => "タイプライターモード オン",
        Msg::StatusTypewriterModeOff => "タイプライターモード オフ",
        Msg::StatusCodeLineNumbersOn => "コード行番号 オン",
        Msg::StatusCodeLineNumbersOff => "コード行番号 オフ",
        Msg::StatusRegexFind => "正規表現検索",
        Msg::StatusLiteralFind => "テキスト検索",
        Msg::StatusPreferences => "設定",
        Msg::StatusWaitingPreferenceResetConfirm => "設定リセットの確認待ち...",
        Msg::StatusPreferencesReset => "設定をリセットしました",
        Msg::StatusPreviewAdaptiveWidthOn => "プレビュー幅自動調整 オン",
        Msg::StatusPreviewAdaptiveWidthOff => "プレビュー幅自動調整 オフ",
        Msg::StatusSyncScrollOn => "同期スクロール オン",
        Msg::StatusSyncScrollOff => "同期スクロール オフ",
        Msg::StatusShowHiddenFilesOn => "非表示ファイルの表示オン",
        Msg::StatusShowHiddenFilesOff => "非表示ファイルの表示オフ",
        Msg::StatusShowCodeFilesOn => "コードファイルの表示オン",
        Msg::StatusShowCodeFilesOff => "コードファイルの表示オフ",
        Msg::StatusStableVisualInlineOn => "インライン記法を隠したままにします",
        Msg::StatusStableVisualInlineOff => "編集中にインライン記法を表示します",
        Msg::StatusOpenInCurrentTabOn => "現在のタブで開くオン",
        Msg::StatusOpenInCurrentTabOff => "現在のタブで開くオフ",
        Msg::StatusMarkdownAutoPairOn => "Markdown 自動ペアオン",
        Msg::StatusMarkdownAutoPairOff => "Markdown 自動ペアオフ",
        Msg::StatusSilentSaveOn => "ファイルへの自動保存オン",
        Msg::StatusSilentSaveOff => "ファイルへの自動保存オフ（復旧のみ）",
        Msg::StatusAutoSaveDelay => "自動保存の間隔: {0}秒",
        Msg::StatusEditorFontSize => "ソースのフォントサイズ: {0}",
        Msg::StatusRenderedFontSize => "閲覧フォントサイズ: {0}",
        Msg::StatusParagraphSpacing => "段落間隔: {0}",
        Msg::StatusCodeThemeLight => "コードハイライト: ライト",
        Msg::StatusCodeThemeDark => "コードハイライト: ダーク",
        Msg::StatusCodeWrapOn => "コード行の折り返しオン",
        Msg::StatusCodeWrapOff => "コード行の折り返しオフ",
        Msg::StatusCodeFontSize => "コードフォントサイズ: {0}",
        Msg::StatusCodeFontSizeFollowReading => "コードフォントサイズは閲覧サイズに追従します",
        Msg::StatusPreferenceResetCanceled => "設定リセットをキャンセルしました",
        Msg::StatusLanguageSet => "言語を設定しました",
        Msg::StatusRecentFilesCleared => "最近使ったファイルをクリアしました",

        Msg::StatusRecoveryFailed => "復元に失敗しました: {0}",
        Msg::StatusOpened => "{0} を開きました",
        Msg::StatusOpenFailed => "開けませんでした: {0}",
        Msg::StatusOpenedFolder => "フォルダー {0} を開きました",
        Msg::StatusWorkspaceFolderMissing => "フォルダーが利用できません: {0}",
        Msg::StatusOpenFolderFailed => "フォルダーを開けませんでした: {0}",
        Msg::StatusAutoSaved => "{0} を自動保存しました",
        Msg::StatusRecoverySaved => "{0} を復元保存しました",
        Msg::StatusAutoSaveFailed => "自動保存に失敗しました: {0}",
        Msg::StatusFindFailed => "検索に失敗しました: {0}",
        Msg::StatusPreferencesSaveFailed => "設定の保存に失敗しました: {0}",
        Msg::StatusSampleThemeSaveFailed => "サンプルテーマの保存に失敗しました: {0}",
        Msg::StatusSaved => "{0} を保存しました",
        Msg::StatusSaveFailed => "保存に失敗しました: {0}",
        Msg::StatusGitSyncRunning => "ノートを同期しています…",
        Msg::StatusGitSyncComplete => "バックアップと同期が完了しました",
        Msg::StatusGitSyncFailed => "バックアップと同期に確認が必要です: {0}",
        Msg::StatusGitSyncNotConfigured => "このワークスペースではバックアップと同期がオフです",
        Msg::StatusGitSyncConfigured => "{0} のバックアップと同期を設定しました",
        Msg::StatusGitIncoming => "受信する更新が {0} 件あります",
        Msg::StatusGitAuthenticationPaused => "再接続するまでバックグラウンド確認を停止しました",
        Msg::StatusGitWorkspaceUpdating => {
            "保存できませんでした。同期後に再試行するか、別のフォルダーに保存してください。"
        }
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\nブランチ: {1}\n現在の Git 変更: {2}\n\n追跡済みファイルと、新しい Markdown、テキスト、対応画像を含めます。隠しファイル、シンボリックリンク、入れ子のリポジトリ、その他のバイナリは確認が必要です。"
        }
        Msg::DialogGitConflictDetail => {
            "{0} に残す版を選択してください。すべての競合を解決した後でマージを完了できます。"
        }
        Msg::StatusSaveCanceled => "保存をキャンセルしました",
        Msg::StatusExportCanceled => "エクスポートをキャンセルしました",
        Msg::StatusChoosingExportLocation => ".{0} の出力先を選択中...",
        Msg::StatusFetchingExportImages => "エクスポートのためにリモート画像を取得中…",
        Msg::StatusExported => "{0} を出力しました",
        Msg::StatusExportedEngine => "{0} を出力しました（pandocエンジン）",
        Msg::StatusExportedBuiltin => "{0} を出力しました（内蔵ライター）",
        Msg::StatusExportedBuiltinPandocMissing => {
            "{0} を出力しました（内蔵ライター — pandocが見つかりません。インストールするとより高品質な出力が可能です）"
        }
        Msg::StatusExportedBuiltinConversionFailed => {
            "{0} を出力しました（内蔵ライター — pandocの変換に失敗しました）"
        }
        Msg::StatusExportFailed => "エクスポートに失敗しました: {0}",
        Msg::StatusPublishingOpening => "ローカルWeChat公開ワークスペースを開いています…",
        Msg::StatusOrganizeRequiresSave => "ローカル画像を整理する前に文書を保存してください。",
        Msg::StatusOrganizeNothingToDo => "整理が必要なローカル画像はありません。",
        Msg::StatusOrganizeWaitingConfirm => "ローカル画像の整理の確認を待っています…",
        Msg::StatusOrganizeCanceled => "ローカル画像の整理をキャンセルしました。",
        Msg::StatusPublishingOpened => "ローカルWeChat公開ワークスペースを開きました",
        Msg::StatusPublishSetupFailed => "公開ワークスペースの準備に失敗しました: {0}",
        Msg::StatusPublishLaunchFailed => "既定のブラウザーを開けませんでした: {0}",
        Msg::StatusCreated => "{0} を作成しました",
        Msg::StatusCreateFileFailed => "ファイルの作成に失敗しました: {0}",
        Msg::StatusCreateFolderFailed => "フォルダの作成に失敗しました: {0}",
        Msg::StatusRenamedTo => "{0} に名前を変更しました",
        Msg::StatusRenameFailed => "名前の変更に失敗しました: {0}",
        Msg::StatusDeleted => "{0} を削除しました",
        Msg::StatusDeleteFailed => "削除に失敗しました: {0}",
        Msg::StatusShownInFileManager => "システムのファイルマネージャーで表示: {0}",
        Msg::StatusCopiedPath => "パスをコピーしました: {0}",
        Msg::StatusCopiedRelativePath => "相対パスをコピーしました: {0}",
        Msg::StatusCopyPathFailed => "パスをコピーできませんでした: {0}",
        Msg::StatusMovedTo => "{0} に移動しました",
        Msg::StatusMoveFailed => "移動できませんでした: {0}",
        Msg::StatusMoveNameCollision => "移動先に {0} が既に存在します",
        Msg::StatusMoveInvalid => "この項目をその場所へ移動できません",
        Msg::StatusShowInFileManagerFailed => {
            "システムのファイルマネージャーでの表示に失敗しました: {0}"
        }
        Msg::StatusTheme => "テーマ: {0}",
        Msg::StatusSystemLightTheme => "ライトテーマ: {0}",
        Msg::StatusSystemDarkTheme => "ダークテーマ: {0}",
        Msg::StatusMatches => "{0} 件の一致",
        Msg::StatusReplaceFailed => "置換に失敗しました: {0}",
        Msg::StatusReplacedMatches => "{0} 件の一致を置換しました",
        Msg::StatusMatchPosition => "一致 {0} / {1} (行 {2}:{3})",
        Msg::StatusFilesVisible => "{0} 個のファイルを表示中",
        Msg::StatusFileMatches => "{0} 件のファイル一致",

        Msg::DialogButtonOk => "OK",
        Msg::DialogButtonCancel => "キャンセル",
        Msg::DialogButtonEnableGitSync => "バックアップと同期をオンにする",
        Msg::DialogButtonThisComputer => "このコンピューターの版",
        Msg::DialogButtonRemoteVersion => "同期済みの版",
        Msg::DialogButtonFinishMerge => "完了して同期を続ける",
        Msg::DialogButtonFinishAndPush => "完了してアップロード",
        Msg::DialogButtonAbortMerge => "今回の同期を取り消す",
        Msg::DialogButtonDiscard => "破棄",
        Msg::DialogButtonDelete => "削除",
        Msg::DialogButtonReset => "リセット",
        Msg::DialogButtonRestore => "復元",
        Msg::DialogButtonSave => "保存",
        Msg::DialogButtonDontSave => "保存しない",
        Msg::DialogButtonExitWithoutSaving => "保存せずに終了",
        Msg::DialogButtonDiscardAndCloseTabs => "すべて破棄して閉じる",
        Msg::DialogButtonKeepOpen => "開いたままにする",
        Msg::DialogButtonDownloadAndInstall => "ダウンロードしてインストール",
        Msg::DialogButtonDownloadUpdate => "更新をダウンロード",
        Msg::DialogButtonDownloadManually => "手動でダウンロード",
        Msg::DialogButtonLater => "後で",

        Msg::DialogAboutTitle => "Markionについて",
        Msg::DialogMarkdownReferenceTitle => "Markdownリファレンス",
        Msg::DialogMarkdownReferenceTutorial => "Kenhuang Markdownチュートリアル",
        Msg::DialogAboutVersion => "バージョン: {0}",
        Msg::DialogAboutDescription => {
            "RustとGPUIで構築されたローカルファーストのMarkdownエディタです。"
        }
        Msg::DialogAboutProjectWebsite => "プロジェクトサイト",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => {
            "役に立ったら、GitHub で Star をお願いします。ありがとうございます！"
        }
        Msg::DialogAboutStarLink => "GitHub で Star",
        Msg::DialogUpToDateTitle => "最新です",
        Msg::DialogUpToDateDetail => "Markion は最新のバージョンを実行しています。",
        Msg::DialogUpdateAvailableTitle => "更新があります",
        Msg::DialogUpdateAvailableDetail => "Markion {0} が利用可能です。",
        Msg::DialogUpdateCheckFailedTitle => "更新確認に失敗しました",
        Msg::DialogUpdateCheckFailedDetail => {
            "更新を確認できませんでした:

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "更新前に変更を保存してください",
        Msg::DialogUpdateSaveFirstDetail => {
            "開いているすべての文書を保存してから、もう一度更新を確認してください。"
        }
        Msg::DialogUpdateInstallFailedTitle => "自動更新に失敗しました",
        Msg::DialogUpdateInstallFailedDetail => {
            "更新をダウンロード、検証、または開始できませんでした:

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "更新をインストールしました",
        Msg::DialogUpdateInstalledRestartDetail => {
            "新しいバージョンはインストール済みです。Markion を再起動すると利用できます。"
        }
        Msg::DialogShortcutsTitle => "キーボードショートカット",
        Msg::DialogPreferencesTitle => "設定",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_JA,
        Msg::DialogRestoreTitle => "未保存の文書を復元しますか？",
        Msg::DialogRestoreDetail => "Markionが未保存の復元ファイルを見つけました:\n{0}",
        Msg::DialogDiscardTitle => "未保存の変更を破棄しますか？",
        Msg::DialogDiscardNewDetail => "現在の変更を保存せずに新しい文書を作成します。",
        Msg::DialogDiscardOpenDetail => "現在の変更を保存せずに別の文書を開きます。",
        Msg::DialogDiscardOpenTreeDetail => "現在の変更を保存せずに {0} を開きます。",
        Msg::DialogExitTitle => "終了する前に変更を保存しますか？",
        Msg::DialogExitDetail => "{0} 件の文書に未保存の変更があります。",
        Msg::DialogCloseUnsavedTitle => "{0} への変更を保存しますか？",
        Msg::DialogCloseUnsavedDetail => "保存しない場合、変更は失われます。",
        Msg::DialogCloseTabsDirtyTitle => "未保存のタブを開いたままにしました",
        Msg::DialogCloseTabsDirtyDetail => {
            "未保存の変更がある {0} 個のタブを開いたままにしています。個別に保存して閉じるか、今すぐすべての変更を破棄して閉じられます。"
        }
        Msg::DialogDeleteTitle => "選択したファイルツリーの項目を削除しますか？",
        Msg::DialogDeleteDetail => "{0} をディスクから削除します。",
        Msg::DialogDeleteFolderRecursiveTitle => "フォルダとその中身をすべて削除しますか？",
        Msg::DialogDeleteFolderRecursiveDetail => {
            "フォルダ {0} とその中のすべてのファイルが完全に削除されます。"
        }
        Msg::DialogResetTitle => "設定をリセットしますか？",
        Msg::DialogResetDetail => {
            "テーマ、集中モード、タイプライターモード、コード行番号、プレビュー幅、サイドバーの設定がデフォルトに戻ります。"
        }
        Msg::PromptOpenMarkdown => "文書または画像を開く",
        Msg::PromptOpenFolder => "フォルダーを開く",
        Msg::FileTypeMarkdown => "Markdown文書",
        Msg::FileTypeStyledHtml => "HTML文書",
        Msg::FileTypePlainHtml => "プレーンHTML文書",
        Msg::FileTypePdf => "PDF文書",
        Msg::FileTypeLatex => "LaTeX文書",
        Msg::FileTypeDocx => "Word文書（DOCX）",
        Msg::FileTypePng => "PNG画像",
        Msg::FileTypeJpeg => "JPEG画像",
        Msg::ItemImportDocx => "Word（.docx）をインポート",
        Msg::ItemCancelDocxImport => "Word インポートをキャンセル",
        Msg::PromptImportDocx => "Word 文書をインポート",
        Msg::ItemImportDocument => "文書をインポート（.html / .odt / .epub）…",
        Msg::PromptImportDocument => "HTML・ODT・EPUB 文書をインポート",
        Msg::FileTypeImportableDocument => "インポート可能な文書（HTML、ODT、EPUB）",
        Msg::StatusDocImportReading => "文書を変換中…",
        Msg::StatusDocImportFailed => "文書のインポートに失敗しました: {0}",
        Msg::StatusDocImportEmpty => "変換できるテキストが文書内に見つかりませんでした",
        Msg::PromptSaveImportedMarkdown => "変換した Markdown を保存",
        Msg::StatusDocxImportReading => "Word 文書を変換中…",
        Msg::StatusDocxImportCanceled => "Word インポートをキャンセルしました",
        Msg::StatusDocxImportFailed => "Word インポートに失敗しました: {0}",
        Msg::StatusDocxImportSaving => "変換した文書を保存中…",
        Msg::StatusDocxImportSavedOpenFailed => {
            "インポート結果を {0} に保存しましたが、開けませんでした: {1}"
        }
        Msg::StatusDocxImportSavedWithRemnants => {
            "インポート結果を {0} に保存しました。一時ファイルの削除が必要です: {1}"
        }
        Msg::StatusDocxImportDestinationOpen => "選択した保存先は既に開かれています: {0}",
        Msg::DocxErrorRead => "選択したファイルを読み込めませんでした: {0}",
        Msg::DocxErrorSourceTooLarge => "DOCX が 20 MiB の上限を超えています",
        Msg::DocxErrorMacroEnabled => "マクロ有効 Word 文書には対応していません",
        Msg::DocxErrorEncrypted => "暗号化された Word 文書には対応していません",
        Msg::DocxErrorLimitExceeded => "文書が安全なインポート上限を超えています",
        Msg::DocxErrorDeadline => "Word の変換が制限時間を超えました",
        Msg::DocxErrorEmpty => "復元できる文書内容が見つかりません",
        Msg::DocxErrorInvalidDocument => "選択したファイルは対応する有効な DOCX 文書ではありません",
        Msg::DialogDocxImportTitle => "Word インポートレポート",
        Msg::DialogDocxImportSummary => {
            "{0} 段落、{1} 表、{2} 画像、{3} 脚注を変換しました。\n診断: 情報 {4} 件、書式変更 {5} 件、内容欠落の可能性 {6} 件。\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "Markdown として保存",
        Msg::DialogButtonOpenImportedDraft => "未保存の下書きとして開く",
        Msg::DocxImportDraftTooLarge => {
            "埋め込み画像が下書きのサイズ上限を超えています。Markdown として保存すると、画像を別のフォルダーに保存できます。"
        }
        Msg::DialogButtonContinueImport => "内容欠落を承知して続行",
        Msg::DiagnosticInfo => "情報",
        Msg::DiagnosticFormattingLoss => "書式変更",
        Msg::DiagnosticContentLoss => "内容欠落の可能性",
        Msg::DocxDiagLayoutNormalized => "ページレイアウトを Markdown 向けに正規化しました",
        Msg::DocxDiagHeadingDepthReduced => "見出しの深さを減らしました",
        Msg::DocxDiagNumberingNormalized => "リスト番号を正規化しました",
        Msg::DocxDiagUnsafeHyperlink => "安全でないリンクを省略しました",
        Msg::DocxDiagMissingBookmark => "ブックマークのリンク先が見つかりません",
        Msg::DocxDiagMergedTableHtml => "結合セルを含む表を HTML として保持しました",
        Msg::DocxDiagComplexTableSimplified => "複雑な表を簡略化しました",
        Msg::DocxDiagFloatingImageNormalized => "浮動画像を行内画像に変換しました",
        Msg::DocxDiagMissingImage => "画像が見つかりません",
        Msg::DocxDiagUnsupportedImage => "未対応の画像形式です",
        Msg::DocxDiagUnsupportedEquation => "数式を表現できませんでした",
        Msg::DocxDiagRevisionsAccepted => "変更履歴を承認済み表示として取り込みました",
        Msg::DocxDiagAmbiguousRevision => "変更履歴の解釈が曖昧です",
        Msg::DocxDiagUnsupportedContent => "未対応の文書内容を省略しました",
        Msg::DocxDiagExternalResourceBlocked => "外部リソースをブロックしました",
        Msg::DocxDiagFieldResultPreserved => "フィールド結果を表示テキストとして保持しました",

        Msg::SummaryFilesUnit => "ファイル",
        Msg::SummaryMatchesUnit => "件",

        Msg::FileTreeFilterPlaceholder => "ファイルを絞り込み",
        Msg::FileTreeFilterActive => "絞り込み: {0}",
        Msg::FileTreeWorkspaceFallback => "ワークスペース",
        Msg::FileTreeMoreHidden => "... 他 {0} 件（絞り込みで絞る）",
        Msg::FileTreeEmptyState => "Markdown またはテキストファイルを開くとここに表示されます。",
        Msg::FileTreeRecentWorkspaces => "最近のフォルダー",
        Msg::FileTreeContextOpen => "開く",
        Msg::FileTreeContextOpenInNewTab => "新しいタブで開く",
        Msg::FileTreeContextCreateFile => "新しいファイル",
        Msg::FileTreeContextCreateFolder => "新しいフォルダ",
        Msg::FileTreeContextRename => "名前を変更",
        Msg::FileTreeContextDuplicate => "複製を作成",
        Msg::FileTreeDuplicateMarker => "コピー",
        Msg::FileTreeContextDelete => "削除",
        Msg::FileTreeContextShowInFileManager => "システムのファイルマネージャーで表示",
        Msg::FileTreeContextCopyPath => "パスをコピー",
        Msg::FileTreeContextCopyRelativePath => "相対パスをコピー",
        Msg::FileTreeContextRefresh => "更新",
        Msg::FileTreeContextFilterFiles => "ファイルを絞り込み",
        Msg::FileTreeNamePromptLabel => "名前",
        Msg::StatusNamingEntry => "名前を入力してEnterを押してください（Escでキャンセル）",
        Msg::StatusNameRequired => "名前を入力してください",

        Msg::PrefOn => "オン",
        Msg::PrefOff => "オフ",
        Msg::PrefSidebarHidden => "非表示",
        Msg::CustomThemeLabel => "{0}（カスタム）",

        Msg::PrefPanelTitle => "設定",
        Msg::PrefPanelThemeSection => "テーマ",
        Msg::PrefPanelFollowSystemAppearance => "システムの外観に合わせる",
        Msg::PrefPanelSystemLightTheme => "ライトテーマ",
        Msg::PrefPanelSystemDarkTheme => "ダークテーマ",
        Msg::PrefPanelLanguageSection => "言語",
        Msg::PrefPanelOtherSection => "その他",
        Msg::PrefPanelStartupSection => "起動",
        Msg::PrefPanelStartupRestore => "前回のセッションを復元",
        Msg::PrefPanelStartupBlank => "空白の文書",
        Msg::PrefPanelStartupFile => "指定したファイルを開く…",
        Msg::PrefPanelStartupFolder => "指定したフォルダーを開く…",
        Msg::PrefPanelStartupHint => "変更は次回の起動時に適用されます。",
        Msg::StatusConfiguredStartupUnavailable => {
            "起動時に開くパスを利用できません。環境設定 → 一般で選択を確認してください。"
        }
        Msg::QuickOpen => "クイックオープン",
        Msg::QuickCommands => "コマンド",
        Msg::QuickHeadings => "見出し",
        Msg::QuickNoMatches => "一致なし",
        Msg::QuickPin => "現在のワークスペースを固定",
        Msg::QuickUnpin => "固定を解除",
        Msg::QuickPinned => "固定済み",
        Msg::RememberReading => "読書位置を記憶",
        Msg::ForgetReading => "読書位置を消去",
        Msg::ReturnToPlace => "前の位置に戻る",
        Msg::LongForm => "長文執筆",
        Msg::Measure => "行幅",
        Msg::OriginalWidth => "標準幅",
        Msg::TryStyle => "試す",
        Msg::WritingSample => {
            "朝の光が窓に差し込み、川を渡る始発電車の音が聞こえる。The city slowly wakes up.\n朝の記録 · 07:30"
        }
        Msg::Immersive => "執筆に没頭",
        Msg::ExitImmersive => "執筆モードを終了",
        Msg::FindPreference => "設定を検索",
        Msg::NoPreference => "該当する設定はありません",
        Msg::PrefPanelTypographySection => "文書の文字設定",
        Msg::PrefPanelAutoSaveSection => "自動保存",
        Msg::PrefPanelGitSection => "バックアップと同期",
        Msg::PrefPanelGitBackgroundCheck => "現在のワークスペースの更新をバックグラウンドで確認",
        Msg::PrefPanelSilentSave => "ファイルへ自動保存",
        Msg::PrefPanelAutoSaveDelay => "アイドル間隔",
        Msg::PrefPanelEditorFontSize => "ソースのフォントサイズ",
        Msg::PrefPanelRenderedFontSize => "閲覧フォントサイズ",
        Msg::PrefPanelParagraphSpacing => "段落間隔",
        Msg::PrefPanelEditorFontFamily => "ソースのフォント",
        Msg::PrefPanelRenderedFontFamily => "閲覧フォント",
        Msg::PrefPanelCodeFontFamily => "コードフォント",
        Msg::PrefPanelFontFollowTheme => "テーマに従う({0})",
        Msg::PrefPanelFontFollowThemeAction => "テーマに従う",
        Msg::PrefPanelFontChangeAction => "変更…",
        Msg::PrefPanelFontNotInstalled => {
            "このコンピューターにインストールされていないため、代替フォントが使われます"
        }
        Msg::StatusFontFamilyApplied => "{0}:{1}",
        Msg::StatusFontFamilyFollowTheme => "{0}はテーマに従います",
        Msg::PrefPanelFocusMode => "集中モード",
        Msg::PrefPanelTypewriterMode => "タイプライターモード",
        Msg::PrefPanelCodeLineNumbers => "コード行番号",
        Msg::PrefCompactSpacing => "間隔を詰める",
        Msg::PrefVisualSourceLines => "ビジュアル編集にソース行番号を表示",
        Msg::PrefReadOutlineFollow => "閲覧時にアウトラインがスクロールに追従",
        Msg::StatusReadingUnits => "本文 {0}（漢字・単語、コードブロックを除く）",
        Msg::StatusSourceCounts => "原文 · {0}",
        Msg::PrefPanelCodeSection => "コードブロック",
        Msg::PrefPanelCodeTheme => "コードハイライトテーマ",
        Msg::PrefPanelCodeThemeLight => "ライト",
        Msg::PrefPanelCodeThemeDark => "ダーク",
        Msg::PrefPanelCodeWrap => "長い行を折り返す",
        Msg::PrefPanelVisualCodeFolding => "ビジュアル編集でコードの折りたたみを許可",
        Msg::PrefPanelCodeFontSize => "コードフォントサイズ",
        Msg::PrefPanelCodeFontFollowReading => "閲覧サイズに追従",
        Msg::PrefPanelPreviewAdaptiveWidth => "プレビュー幅自動調整",
        Msg::PrefPanelSidebar => "サイドバー",
        Msg::PrefPanelOutlinePosition => "アウトラインの位置",
        Msg::PrefPanelOutlineLeft => "左側",
        Msg::PrefPanelOutlineRight => "右側",
        Msg::PrefPanelSyncScroll => "同期スクロール",
        Msg::PrefPanelShowHiddenFiles => "非表示ファイルを表示",
        Msg::PrefPanelShowCodeFiles => "コードファイルを表示",
        Msg::EditorPlaceholderSource => "入力を開始...",
        Msg::PrefPanelStableVisualInline => "編集中もインライン記法を隠す",
        Msg::VisualInlineEditLink => "リンクを編集",
        Msg::VisualInlineEditFormula => "数式を編集",
        Msg::VisualInlineFormulaLabel => "数式",
        Msg::VisualInlineEditSource => "ソースを編集",
        Msg::VisualInlineSourceLabel => "ソース",
        Msg::PrefPanelOpenInCurrentTab => "現在のタブでドキュメントを開く",
        Msg::PrefPanelSingleInstance => "単一インスタンスで開く",
        Msg::PrefPanelMarkdownAutoPair => "Markdown 自動ペア",
        Msg::PrefPanelSlashCommands => "/ 入力でクイックコマンドを表示",
        Msg::PrefPanelSelectionToolbar => "テキスト選択時に書式ツールバーを表示",
        Msg::PrefPanelPunctuationAdjacentBold => "句読点を含む太字の空白を省略",
        Msg::PrefPanelHeadingMenu => "見出しメニュー",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "閉じる",
        Msg::PrefPanelTabGeneral => "一般",
        Msg::PrefPanelTabAppearance => "外観",
        Msg::PrefPanelTabShortcuts => "ショートカット",
        Msg::PrefPanelTabExport => "エクスポート",
        Msg::PrefExportEngineSection => "エクスポートエンジン",
        Msg::PrefExportBackendBuiltin => "内蔵ライター（既定）",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "pandocの可用性を確認中…",
        Msg::PrefExportPandocFound => "pandocが見つかりました",
        Msg::PrefExportPandocMissing => {
            "pandocが見つかりません — エクスポートは内蔵ライターにフォールバックします"
        }
        Msg::PrefExportPandocSection => "Pandocオプション",
        Msg::PrefExportPandocPath => "pandocプログラムのパス",
        Msg::PrefExportPandocPathAuto => "自動（システムPATH）",
        Msg::PrefExportReferenceDoc => "Word参照テンプレート",
        Msg::PrefExportReferenceDocBundled => "同梱テンプレート",
        Msg::PrefExportBrowseAction => "参照…",
        Msg::PrefExportResetAction => "リセット",
        Msg::PrefExportPdfEngine => "PDFエンジン",
        Msg::PrefExportDocxSection => "Word（DOCX）",
        Msg::PrefExportDocxPageSize => "ページサイズ",
        Msg::PrefExportDocxToc => "目次（pandoc）",
        Msg::PrefExportDocxImages => "画像",
        Msg::PrefExportDocxImagesEmbed => "画像を埋め込む",
        Msg::PrefExportDocxImagesText => "画像をテキストとして出力",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "ページサイズ",
        Msg::PrefExportPdfMargin => "ページ余白（mm）",
        Msg::PrefExportPdfToc => "目次",
        Msg::PrefExportPdfPageNumbers => "ページ番号",
        Msg::PrefExportPickPandocTitle => "pandocプログラムを選択",
        Msg::PrefExportPickReferenceTitle => "Word参照テンプレートを選択",
        Msg::PrefExportPickReferenceFilter => "Word文書",
        Msg::StatusExportBackendBuiltin => "PDF/Wordエクスポートは内蔵ライターを使用します",
        Msg::StatusExportBackendPandoc => "PDF/Wordエクスポートはpandocを使用します",
        Msg::StatusExportPandocPathReset => "pandocのパスをシステムPATHに戻しました",
        Msg::StatusExportPandocPathSet => "pandocプログラムのパスを{0}に設定しました",
        Msg::StatusExportReferenceDocSet => "Word参照テンプレートを{0}に設定しました",
        Msg::StatusExportReferenceDocReset => "Word参照テンプレートを同梱の既定に戻しました",
        Msg::ShortcutCapturePrompt => "キーを押してください…（Escで取消）",
        Msg::ShortcutErrorNotAssignable => {
            "このキーは割り当てできません。修飾キーを追加するか F1〜F12 を使用してください。"
        }
        Msg::ShortcutErrorConflict => "すでに {0} が使用しています",
        Msg::ShortcutResetAction => "リセット",
        Msg::StatusShortcutUpdated => "ショートカットを {0} に設定しました",
        Msg::StatusShortcutReset => "ショートカットを既定に戻しました",
        Msg::DiagramLoading => "図を描画しています…",
        Msg::DiagramZoomHint => "クリックして拡大",
        Msg::DiagramUnsupported => "この図形式はサポートされていません。",
        Msg::DiagramInputTooLarge => "図のソースがサイズ上限を超えています。",
        Msg::DiagramInvalidSource => "図のソースが無効です。",
        Msg::DiagramUnsafeOutput => "安全上の理由で図の出力をブロックしました。",
        Msg::DiagramRenderFailed => "図の描画に失敗しました。",
        Msg::MathRendering => "数式を描画しています…",
        Msg::MathInvalid => "数式が無効です。",
        Msg::MathTooLarge => "数式が描画サイズの上限を超えています。",
        Msg::MathUnsupported => "数式に未対応の記法または文字が含まれています。",
        Msg::MathRenderFailed => "数式の描画に失敗しました。",
        Msg::EditSource => "ソースを編集",
        Msg::TitleModified => "変更あり",
        Msg::TitleSaved => "保存済み",
        Msg::StatusSavedLocally => "ローカルに保存済み",
        Msg::TooltipMinimizeWindow => "最小化",
        Msg::TooltipMaximizeWindow => "最大化",
        Msg::TooltipRestoreWindow => "元に戻す",
        Msg::TooltipCloseWindow => "閉じる",
    }
}

const PREFERENCES_DETAIL_JA: &str = "テーマ: {0}\n集中モード: {1}\nタイプライターモード: {2}\nコード行番号: {3}\nプレビュー幅自動調整: {4}\nサイドバー: {5}\nソースのフォントサイズ: {6}\n閲覧フォントサイズ: {7}\n段落間隔: {8}\nファイルへ自動保存: {12}\n自動保存間隔: {13}秒\n\n設定ファイル: {9}\nカスタムテーマ: {10}\nインストール済みカスタムテーマ: {11}\n行間: {14}%";

// ---------------------------------------------------------------------------
// French
// ---------------------------------------------------------------------------

fn fr(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "Mises à jour",
        Msg::PrefPanelAutomaticUpdateDownloads => "Télécharger automatiquement les mises à jour",
        Msg::PrefPanelUpdateCheckHint => {
            "Vérification toutes les 5 heures. Le redémarrage attend votre confirmation."
        }
        Msg::PrefPanelManualUpdateHint => {
            "Vérification toutes les 5 heures. Cette installation nécessite un téléchargement manuel dans le navigateur."
        }
        Msg::StatusUpdateReady => "Markion {0} est prêt — redémarrez pour mettre à jour",
        Msg::StatusUpdateInstalling => "Installation de la mise à jour…",
        Msg::DialogUpdateReadyTitle => "Mise à jour prête",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} a été téléchargé et vérifié. Redémarrez pour l’installer ou continuez à travailler et mettez à jour plus tard."
        }
        Msg::DialogButtonRestartAndUpdate => "Redémarrer et mettre à jour",

        Msg::PrefPanelLineSpacing => "Interligne (100 % = valeur par défaut)",
        Msg::StatusLineSpacing => "Interligne : {0}",
        Msg::MenuFile => "Fichier",
        Msg::MenuEdit => "Édition",
        Msg::MenuView => "Affichage",
        Msg::MenuParagraph => "Paragraphe",
        Msg::CompactApplicationMenu => "Menu de l’application",
        Msg::CompactAllMenus => "Tous les menus",
        Msg::PrefPanelCompactInterface => "Interface compacte",
        Msg::PrefPanelInterfaceZoom => "Zoom de l’interface",
        Msg::PrefPanelCompactTranslucency => "Interface translucide",
        Msg::CompactShowSidebar => "Afficher la barre latérale",
        Msg::CompactHideSidebar => "Masquer la barre latérale",
        Msg::MenuFormat => "Format",
        Msg::MenuExport => "Exporter",
        Msg::MenuRepository => "Sauvegarde et synchro",
        Msg::MenuHelp => "Aide",
        Msg::ItemNew => "Nouveau",
        Msg::ItemOpen => "Ouvrir",
        Msg::ItemOpenFolder => "Ouvrir un dossier",
        Msg::ItemOpenRecent => "Ouvrir récent",
        Msg::ItemOpenRecentEmpty => "(Aucun fichier récent)",
        Msg::ItemClearRecentFiles => "Effacer les fichiers récents",
        Msg::ItemSave => "Enregistrer",
        Msg::ItemSaveAs => "Enregistrer sous",
        Msg::ItemSaveToPath => "Enregistrer par chemin…",
        Msg::MacSavePathHint => {
            "Saisissez le chemin complet, nom de fichier compris. Le préfixe ~/ est accepté. Aucun fichier ne sera remplacé."
        }
        Msg::MacSavePathInvalid => "Vérifiez le nom du fichier et indiquez un dossier existant.",
        Msg::ItemGitSyncSetup => "Activer la sauvegarde et la synchronisation",
        Msg::ItemGitSyncNow => "Synchroniser maintenant",
        Msg::ItemGitResolveConflict => "Choisir les versions des notes",
        Msg::ItemNewTab => "Nouvel onglet",
        Msg::ItemOpenInNewTab => "Ouvrir dans un nouvel onglet",
        Msg::ItemCloseTab => "Fermer l'onglet",
        Msg::ItemNextTab => "Onglet suivant",
        Msg::ItemPrevTab => "Onglet précédent",
        Msg::ItemExit => "Quitter",
        Msg::ItemUndo => "Annuler",
        Msg::ItemRedo => "Rétablir",
        Msg::ItemCopy => "Copier",
        Msg::ItemCut => "Couper",
        Msg::ItemPaste => "Coller",
        Msg::ItemPastePlain => "Coller sans mise en forme",
        Msg::ItemSelectAll => "Tout sélectionner",
        Msg::ItemPreviewCopyPlain => "Copier en texte brut",
        Msg::ItemPreviewCopyMarkdown => "Copier en Markdown",
        Msg::ItemPreviewCopyHtml => "Copier en HTML",
        Msg::ItemPreviewSelectAll => "Tout sélectionner",
        Msg::ItemPreviewCopyLinkAddress => "Copier l'adresse du lien",
        Msg::ItemCopyCode => "Copier",
        Msg::ItemTabClose => "Fermer l'onglet",
        Msg::ItemTabCloseOthers => "Fermer les autres onglets",
        Msg::ItemTabCloseToTheRight => "Fermer les onglets à droite",
        Msg::ItemTabRename => "Renommer",
        Msg::ItemTabCopyPath => "Copier le chemin du fichier",
        Msg::ItemTabRevealInFileManager => "Afficher dans le gestionnaire de fichiers",
        Msg::ItemToggleView => "Changer le mode d'affichage",
        Msg::ItemSourceSplitPreview => "Source/Aperçu fractionné",
        Msg::ItemVisualEditMode => "Mode édition visuelle",
        Msg::ItemReadMode => "Mode lecture",
        Msg::ItemToggleSidebar => "Afficher/masquer la barre latérale",
        Msg::ItemFiles => "Fichiers",
        Msg::ItemOutline => "Plan",
        Msg::ItemFocusMode => "Mode concentré",
        Msg::ItemTypewriterMode => "Mode machine à écrire",
        Msg::ItemCodeLineNumbers => "Numéros de ligne de code",
        Msg::ItemFind => "Rechercher",
        Msg::ItemReplace => "Remplacer",
        Msg::ItemFindNext => "Rechercher suivant",
        Msg::ItemFindPrevious => "Rechercher précédent",
        Msg::ItemCycleTheme => "Changer le thème",
        Msg::ItemLanguage => "Langue",
        Msg::ItemBold => "Gras",
        Msg::ItemItalic => "Italique",
        Msg::ItemInlineCode => "Code en ligne",
        Msg::ItemStrikethrough => "Barré",
        Msg::ItemUnderline => "Souligné",
        Msg::ItemInlineMath => "Formule en ligne",
        Msg::ItemSuperscript => "Exposant",
        Msg::ItemSubscript => "Indice",
        Msg::ItemClearFormatting => "Effacer la mise en forme",
        Msg::ShowOutlinePane => "Afficher le plan",
        Msg::HideOutlinePane => "Masquer le plan",
        Msg::ContextTableRow => "Ligne",
        Msg::ContextTableColumn => "Colonne",
        Msg::ItemLink => "Lien",
        Msg::ItemImage => "Image",
        Msg::ItemParagraph => "Paragraphe",
        Msg::ItemH1 => "Titre 1",
        Msg::ItemH2 => "Titre 2",
        Msg::ItemH3 => "Titre 3",
        Msg::ItemH4 => "Titre 4",
        Msg::ItemH5 => "Titre 5",
        Msg::ItemH6 => "Titre 6",
        Msg::ItemBullets => "Liste à puces",
        Msg::ItemNumbers => "Liste numérotée",
        Msg::ItemTask => "Tâche",
        Msg::ItemQuote => "Citation",
        Msg::ItemCodeFence => "Bloc de code",
        Msg::ItemFormatTable => "Formater le tableau",
        Msg::ItemAddTableRow => "Ajouter une ligne",
        Msg::ItemDeleteTableRow => "Supprimer la ligne",
        Msg::ItemMoveRowUp => "Déplacer la ligne vers le haut",
        Msg::ItemMoveRowDown => "Déplacer la ligne vers le bas",
        Msg::ItemAddTableColumn => "Ajouter une colonne",
        Msg::ItemDeleteTableColumn => "Supprimer la colonne",
        Msg::ItemExportMarkdown => "Exporter en Markdown",
        Msg::ItemExportHtml => "Exporter en HTML",
        Msg::ItemExportPlainHtml => "Exporter en HTML simple",
        Msg::ItemExportPdf => "Exporter en PDF",
        Msg::ItemExportLatex => "Exporter en LaTeX",
        Msg::ItemExportDocx => "Exporter en DOCX",
        Msg::ItemExportPng => "Exporter en PNG",
        Msg::ItemExportJpeg => "Exporter en JPEG",
        Msg::ItemPublishWechat => "Publier et exporter (MarkNice)",
        Msg::ItemOrganizeLocalImages => "Organiser les images locales…",
        Msg::ItemPreferences => "Préférences",
        Msg::ItemResetPreferences => "Réinitialiser les préférences",
        Msg::ItemKeyboardShortcuts => "Raccourcis clavier",
        Msg::ItemAboutMarkion => "À propos de Markion",
        Msg::ItemCheckForUpdates => "Rechercher des mises à jour…",
        Msg::ItemMarkdownReference => "Référence Markdown",
        Msg::ItemReportIssue => "Signaler un problème",
        Msg::ItemOnlineDocs => "Documentation en ligne",
        Msg::EmptyDraftPrompt => "Commencez à écrire…",
        Msg::ItemExamplesTemplates => "Exemples et modèles",
        Msg::ExamplesGalleryGuides => "Guides",
        Msg::ExamplesGalleryTemplates => "Modèles",
        Msg::ExamplesGalleryClose => "Fermer",
        Msg::StatusExamplesMissing => {
            "Les exemples intégrés sont introuvables. Réinstallez Markion pour restaurer assets/examples."
        }
        Msg::LabelEditor => "Éditeur",
        Msg::LabelPreview => "Aperçu",
        Msg::LabelFiles => "Fichiers",
        Msg::LabelOutline => "Plan",
        Msg::LabelTable => "Tableau",
        Msg::LabelYaml => "YAML",
        Msg::VisualTableDeleteTable => "-Tab",
        Msg::LabelImageAlt => "Texte alternatif",
        Msg::LabelImageDestination => "Destination",
        Msg::LabelImageTitle => "Titre",
        Msg::CodeLanguage => "langage",
        Msg::CodePlainText => "Texte brut",
        Msg::CodeLanguageHint => "Chercher ou saisir un langage",
        Msg::CodeUseLanguage => "Utiliser « {0} »",
        Msg::SearchFind => "Rechercher",
        Msg::SearchReplace => "Remplacer",
        Msg::SearchPrev => "Préc.",
        Msg::SearchNext => "Suiv.",
        Msg::SearchAll => "Tout",
        Msg::SearchLiteral => "Texte",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "Fermer",
        Msg::SearchMoveGrip => "Glisser pour déplacer · double-clic pour réinitialiser",
        Msg::SearchMatchCase => "Respecter la casse",
        Msg::SearchUseRegex => "Expression régulière",
        Msg::SearchReplaceCurrent => "Remplacer",
        Msg::SearchReplaceAll => "Tout remplacer",
        Msg::SearchUpdating => "Mise à jour des résultats…",
        Msg::SearchInvalidRegex => "Expression régulière invalide : {0}",
        Msg::SearchReadReplaceUnavailable => {
            "Le mode Lecture recherche le texte affiché ; le remplacement est indisponible."
        }
        Msg::StatusCaseSensitiveFind => "Recherche sensible à la casse",
        Msg::StatusCaseInsensitiveFind => "Recherche insensible à la casse",
        Msg::StatusReady => "Prêt",
        Msg::StatusContextBranch => "Branche {0}",
        Msg::DialogOrganizeImagesTitle => {
            "Copier les images locales dans le dossier de ressources ?"
        }
        Msg::DialogOrganizeImagesDetail => {
            "{0} image(s) locale(s) hors du périmètre d’aperçu seront copiées dans le dossier de ressources du document et leurs liens réécrits."
        }
        Msg::DialogButtonOrganize => "Organiser",
        Msg::StatusOrganizeCompleted => {
            "{0} image(s) locale(s) organisée(s) ; le document n’est pas enregistré."
        }
        Msg::StatusOrganizePartial => {
            "{0} image(s) locale(s) organisée(s) ; {1} n’ont pas pu être copiées."
        }
        Msg::StatusContextCharacters => "Car. {0}",
        Msg::StatusContextWords => "Mots {0}",
        Msg::StatusContextLineColumn => "L {0}, C {1}",
        Msg::StatusRecoveryAvailable => "Récupération disponible",
        Msg::StatusRecoveredDocument => "Document non enregistré récupéré",
        Msg::StatusRecoveryDiscarded => "Récupération abandonnée",
        Msg::StatusWaitingFileTreeConfirm => "En attente de confirmation de l'arborescence...",
        Msg::StatusOpenCanceled => "Ouverture annulée",
        Msg::StatusOpenFolderCanceled => "Ouverture du dossier annulée",
        Msg::StatusJumpedToHeading => "Aller au titre",
        Msg::StatusNewDocument => "Nouveau document",
        Msg::StatusOpening => "Ouverture...",
        Msg::StatusImageLoading => "Chargement de l’image…",
        Msg::StatusImageActionUnavailable => "Cette action n’est pas disponible pour les images",
        Msg::StatusUnsupportedFile => "Type de fichier non pris en charge : {0}",
        Msg::StatusImageUnavailable => "Image indisponible : {0} ({1})",
        Msg::StatusOpeningFolder => "Ouverture du dossier...",
        Msg::StatusChoosingSaveLocation => "Choisissez un emplacement. Échap pour annuler.",
        Msg::MacSaveLocationHint => "⇧⌘G pour aller au dossier · Esc pour annuler",
        Msg::StatusEditMode => "Mode source",
        Msg::StatusVisualEditMode => "Mode édition visuelle",
        Msg::StatusSplitPreviewMode => "Mode aperçu fractionné",
        Msg::StatusReadMode => "Mode lecture",
        Msg::StatusSidebarShown => "Barre latérale affichée",
        Msg::StatusSidebarHidden => "Barre latérale masquée",
        Msg::StatusOutlineShown => "Plan affiché",
        Msg::StatusOutlineHidden => "Plan masqué",
        Msg::StatusFileTreeShown => "Arborescence affichée",
        Msg::StatusFileTreeHidden => "Arborescence masquée",
        Msg::StatusFilteringFiles => "Filtrage des fichiers",
        Msg::StatusFileTreeRefreshed => "Arborescence actualisée",
        Msg::StatusFileTreeDuplicated => "Copie créée : {0}",
        Msg::StatusFileTreeDuplicateFailed => "Impossible de créer la copie : {0}",
        Msg::StatusSelectTreeEntryFirst => "Sélectionnez d'abord une entrée dans l'arborescence",
        Msg::StatusSaveBeforeRename => "Enregistrez le document actif avant de le renommer",
        Msg::StatusSaveBeforeMove => "Enregistrez les documents non enregistrés avant de déplacer",
        Msg::StatusWaitingDeleteConfirm => "En attente de confirmation de suppression...",
        Msg::StatusDeleteCanceled => "Suppression annulée",
        Msg::StatusAboutMarkion => "À propos de Markion",
        Msg::StatusMarkdownReference => "Référence Markdown",
        Msg::StatusUpdateChecking => "Recherche de mises à jour…",
        Msg::StatusUpdateUpToDate => "Markion est à jour",
        Msg::StatusUpdateAvailable => "Mise à jour disponible : {0}",
        Msg::StatusUpdateCheckFailed => "Échec de la vérification : {0}",
        Msg::StatusUpdateDownloading => "Téléchargement et vérification de Markion {0}…",
        Msg::StatusUpdateInstallFailed => "Échec de la mise à jour automatique : {0}",
        Msg::StatusUpdateInstalledRestart => {
            "Mise à jour installée — redémarrez Markion pour terminer"
        }
        Msg::StatusKeyboardShortcuts => "Raccourcis clavier",
        Msg::StatusUndo => "Annuler",
        Msg::StatusNothingToUndo => "Rien à annuler",
        Msg::StatusRedo => "Rétablir",
        Msg::StatusNothingToRedo => "Rien à rétablir",
        Msg::StatusNoFormattingChange => "Aucun changement de formatage",
        Msg::StatusNoTableAtCursor => "Aucun tableau à la position du curseur",
        Msg::StatusTableAlreadyFormatted => "Tableau déjà formaté",
        Msg::StatusWaitingConfirm => "En attente de confirmation...",
        Msg::StatusCanceled => "Annulé",
        Msg::StatusExitingMarkion => "Fermeture de Markion",
        Msg::StatusWaitingExitConfirm => "En attente de confirmation de fermeture...",
        Msg::StatusExitCanceled => "Fermeture annulée",
        Msg::StatusWaitingQuitConfirm => "En attente de confirmation pour quitter...",
        Msg::StatusEditingFindQuery => "Modification de la requête de recherche",
        Msg::StatusEditingReplacement => "Modification du texte de remplacement",
        Msg::StatusEditing => "Édition",
        Msg::StatusIndentedSelection => "Sélection indentée",
        Msg::StatusOutdentedSelection => "Sélection désindentée",
        Msg::StatusNothingToIndent => "Rien à indenter",
        Msg::StatusNothingToOutdent => "Rien à désindenter",
        Msg::StatusNoEdit => "Pas de modification",
        Msg::StatusClipboardEmpty => "Le presse-papier est vide",
        Msg::StatusCopiedSelection => "Sélection copiée",
        Msg::StatusCopiedPreviewPlain => "Sélection copiée en texte brut",
        Msg::StatusCopiedPreviewMarkdown => "Sélection copiée en Markdown",
        Msg::StatusCopiedPreviewHtml => "Sélection copiée en HTML",
        Msg::StatusCopiedLinkAddress => "Adresse du lien copiée",
        Msg::StatusCodeCopied => "Code copié",
        Msg::StatusPreviewSelectedAll => "Tout le texte de l'aperçu sélectionné",
        Msg::StatusNothingToCopy => "Rien à copier",
        Msg::StatusCutSelection => "Sélection coupée",
        Msg::StatusNothingToCut => "Rien à couper",
        Msg::StatusComposing => "Saisie en cours",
        Msg::StatusSelectedTreeEntry => "Entrée de l'arborescence sélectionnée",
        Msg::StatusNoMatchSelected => "Aucune correspondance sélectionnée",
        Msg::StatusReplacedCurrent => "Correspondance actuelle remplacée",
        Msg::StatusNoMatchesToReplace => "Aucune correspondance à remplacer",
        Msg::StatusFindQueryEmpty => "La requête de recherche est vide",
        Msg::StatusNoMatches => "Aucune correspondance",
        Msg::StatusFmtBold => "Gras",
        Msg::StatusFmtItalic => "Italique",
        Msg::StatusFmtInlineCode => "Code en ligne",
        Msg::StatusFmtLink => "Insérer un lien",
        Msg::StatusFmtImage => "Insérer une image",
        Msg::StatusFmtParagraph => "Paragraphe",
        Msg::StatusFmtHeading => "Titre {0}",
        Msg::StatusFmtBulletedList => "Liste à puces",
        Msg::StatusFmtNumberedList => "Liste numérotée",
        Msg::StatusFmtTaskList => "Liste de tâches",
        Msg::StatusFmtBlockQuote => "Citation",
        Msg::StatusFmtCodeBlock => "Bloc de code",
        Msg::StatusFmtFormatTable => "Formater le tableau",
        Msg::StatusFmtAddRow => "Ajouter une ligne de tableau",
        Msg::StatusFmtDeleteRow => "Supprimer une ligne de tableau",
        Msg::StatusFmtMoveRowUp => "Déplacer la ligne vers le haut",
        Msg::StatusFmtMoveRowDown => "Déplacer la ligne vers le bas",
        Msg::StatusFmtAddColumn => "Ajouter une colonne de tableau",
        Msg::StatusFmtDeleteColumn => "Supprimer une colonne de tableau",
        Msg::StatusFocusModeOn => "Mode concentré activé",
        Msg::StatusFocusModeOff => "Mode concentré désactivé",
        Msg::StatusTypewriterModeOn => "Mode machine à écrire activé",
        Msg::StatusTypewriterModeOff => "Mode machine à écrire désactivé",
        Msg::StatusCodeLineNumbersOn => "Numéros de ligne activés",
        Msg::StatusCodeLineNumbersOff => "Numéros de ligne désactivés",
        Msg::StatusRegexFind => "Recherche par expression régulière",
        Msg::StatusLiteralFind => "Recherche littérale",
        Msg::StatusPreferences => "Préférences",
        Msg::StatusWaitingPreferenceResetConfirm => {
            "En attente de confirmation de réinitialisation..."
        }
        Msg::StatusPreferencesReset => "Préférences réinitialisées",
        Msg::StatusPreviewAdaptiveWidthOn => "Largeur adaptative de l'aperçu activée",
        Msg::StatusPreviewAdaptiveWidthOff => "Largeur adaptative de l'aperçu désactivée",
        Msg::StatusSyncScrollOn => "Défilement synchronisé activé",
        Msg::StatusSyncScrollOff => "Défilement synchronisé désactivé",
        Msg::StatusShowHiddenFilesOn => "Afficher les fichiers cachés activé",
        Msg::StatusShowHiddenFilesOff => "Afficher les fichiers cachés désactivé",
        Msg::StatusShowCodeFilesOn => "Afficher les fichiers de code activé",
        Msg::StatusShowCodeFilesOff => "Afficher les fichiers de code désactivé",
        Msg::StatusStableVisualInlineOn => "La syntaxe en ligne reste masquée",
        Msg::StatusStableVisualInlineOff => "La syntaxe en ligne réapparaît pendant l'édition",
        Msg::StatusOpenInCurrentTabOn => "Ouvrir dans l'onglet actif activé",
        Msg::StatusOpenInCurrentTabOff => "Ouvrir dans l'onglet actif désactivé",
        Msg::StatusMarkdownAutoPairOn => "Appariement Markdown activé",
        Msg::StatusMarkdownAutoPairOff => "Appariement Markdown désactivé",
        Msg::StatusSilentSaveOn => "Enregistrement auto vers le fichier activé",
        Msg::StatusSilentSaveOff => {
            "Enregistrement auto vers le fichier désactivé (récupération seule)"
        }
        Msg::StatusAutoSaveDelay => "Délai d'enregistrement auto : {0}s",
        Msg::StatusEditorFontSize => "Taille de la source : {0}",
        Msg::StatusRenderedFontSize => "Taille de lecture : {0}",
        Msg::StatusParagraphSpacing => "Espacement des paragraphes : {0}",
        Msg::StatusCodeThemeLight => "Thème de code : clair",
        Msg::StatusCodeThemeDark => "Thème de code : sombre",
        Msg::StatusCodeWrapOn => "Retour à la ligne du code activé",
        Msg::StatusCodeWrapOff => "Retour à la ligne du code désactivé",
        Msg::StatusCodeFontSize => "Taille de police du code : {0}",
        Msg::StatusCodeFontSizeFollowReading => {
            "La taille du code suit désormais la taille de lecture"
        }
        Msg::StatusPreferenceResetCanceled => "Réinitialisation des préférences annulée",
        Msg::StatusLanguageSet => "Langue définie",
        Msg::StatusRecentFilesCleared => "Fichiers récents effacés",
        Msg::StatusRecoveryFailed => "Échec de la récupération : {0}",
        Msg::StatusOpened => "{0} ouvert",
        Msg::StatusOpenFailed => "Échec de l'ouverture : {0}",
        Msg::StatusOpenedFolder => "Dossier ouvert : {0}",
        Msg::StatusWorkspaceFolderMissing => "Dossier indisponible : {0}",
        Msg::StatusOpenFolderFailed => "Échec de l'ouverture du dossier : {0}",
        Msg::StatusAutoSaved => "{0} enregistré automatiquement",
        Msg::StatusRecoverySaved => "{0} sauvegardé pour récupération",
        Msg::StatusAutoSaveFailed => "Échec de l'enregistrement automatique : {0}",
        Msg::StatusFindFailed => "Échec de la recherche : {0}",
        Msg::StatusPreferencesSaveFailed => "Échec de l'enregistrement des préférences : {0}",
        Msg::StatusSampleThemeSaveFailed => "Échec de l'enregistrement du thème d'exemple : {0}",
        Msg::StatusSaved => "{0} enregistré",
        Msg::StatusSaveFailed => "Échec de l'enregistrement : {0}",
        Msg::StatusGitSyncRunning => "Synchronisation des notes…",
        Msg::StatusGitSyncComplete => "Sauvegarde et synchronisation terminées",
        Msg::StatusGitSyncFailed => {
            "La sauvegarde et la synchronisation nécessitent une action : {0}"
        }
        Msg::StatusGitSyncNotConfigured => {
            "La sauvegarde et la synchronisation sont désactivées pour cet espace"
        }
        Msg::StatusGitSyncConfigured => "Sauvegarde et synchronisation prêtes pour {0}",
        Msg::StatusGitIncoming => "{0} mises à jour entrantes sont prêtes",
        Msg::StatusGitAuthenticationPaused => {
            "Les vérifications en arrière-plan sont suspendues jusqu’à la reconnexion"
        }
        Msg::StatusGitWorkspaceUpdating => {
            "Échec de l’enregistrement. Réessayez après la synchronisation ou choisissez un autre dossier."
        }
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\nBranche : {1}\nModifications Git actuelles : {2}\n\nLes fichiers suivis, les nouveaux fichiers Markdown et texte, ainsi que les images prises en charge seront inclus. Les fichiers cachés, liens symboliques, dépôts imbriqués et autres binaires exigent une vérification."
        }
        Msg::DialogGitConflictDetail => {
            "Choisissez la version à conserver pour {0}. Vous pourrez terminer la fusion après avoir résolu tous les conflits."
        }
        Msg::StatusSaveCanceled => "Enregistrement annulé",
        Msg::StatusExportCanceled => "Exportation annulée",
        Msg::StatusChoosingExportLocation => "Choix de l'emplacement d'export .{0}...",
        Msg::StatusFetchingExportImages => "Récupération des images distantes pour l'export…",
        Msg::StatusExported => "{0} exporté",
        Msg::StatusExportedEngine => "{0} exporté (moteur pandoc)",
        Msg::StatusExportedBuiltin => "{0} exporté (convertisseur intégré)",
        Msg::StatusExportedBuiltinPandocMissing => {
            "{0} exporté (convertisseur intégré — pandoc introuvable ; installez pandoc pour un meilleur rendu)"
        }
        Msg::StatusExportedBuiltinConversionFailed => {
            "{0} exporté (convertisseur intégré — échec de la conversion pandoc)"
        }
        Msg::StatusExportFailed => "Échec de l'exportation : {0}",
        Msg::StatusPublishingOpening => "Ouverture de l’espace local de publication WeChat…",
        Msg::StatusOrganizeRequiresSave => {
            "Enregistrez le document avant d’organiser les images locales."
        }
        Msg::StatusOrganizeNothingToDo => "Aucune image locale à organiser.",
        Msg::StatusOrganizeWaitingConfirm => {
            "En attente de confirmation pour organiser les images locales…"
        }
        Msg::StatusOrganizeCanceled => "Organisation des images locales annulée.",
        Msg::StatusPublishingOpened => "Espace local de publication WeChat ouvert",
        Msg::StatusPublishSetupFailed => "Échec de la préparation de l’espace de publication : {0}",
        Msg::StatusPublishLaunchFailed => "Impossible d’ouvrir le navigateur par défaut : {0}",
        Msg::StatusCreated => "{0} créé",
        Msg::StatusCreateFileFailed => "Échec de la création du fichier : {0}",
        Msg::StatusCreateFolderFailed => "Échec de la création du dossier : {0}",
        Msg::StatusRenamedTo => "Renommé en {0}",
        Msg::StatusRenameFailed => "Échec du renommage : {0}",
        Msg::StatusDeleted => "{0} supprimé",
        Msg::StatusDeleteFailed => "Échec de la suppression : {0}",
        Msg::StatusShownInFileManager => "Affiché dans le gestionnaire de fichiers : {0}",
        Msg::StatusCopiedPath => "Chemin copié : {0}",
        Msg::StatusCopiedRelativePath => "Chemin relatif copié : {0}",
        Msg::StatusCopyPathFailed => "Impossible de copier le chemin : {0}",
        Msg::StatusMovedTo => "Déplacé vers {0}",
        Msg::StatusMoveFailed => "Impossible de déplacer : {0}",
        Msg::StatusMoveNameCollision => "Un élément nommé {0} existe déjà dans la destination",
        Msg::StatusMoveInvalid => "Cette cible ne peut pas recevoir cet élément",
        Msg::StatusShowInFileManagerFailed => {
            "Échec de l'affichage dans le gestionnaire de fichiers : {0}"
        }
        Msg::StatusTheme => "Thème : {0}",
        Msg::StatusSystemLightTheme => "Thème clair : {0}",
        Msg::StatusSystemDarkTheme => "Thème sombre : {0}",
        Msg::StatusMatches => "{0} correspondances",
        Msg::StatusReplaceFailed => "Échec du remplacement : {0}",
        Msg::StatusReplacedMatches => "{0} correspondances remplacées",
        Msg::StatusMatchPosition => "Correspondance {0} sur {1} à {2}:{3}",
        Msg::StatusFilesVisible => "{0} fichiers visibles",
        Msg::StatusFileMatches => "{0} correspondances de fichiers",
        Msg::DialogButtonOk => "OK",
        Msg::DialogButtonCancel => "Annuler",
        Msg::DialogButtonEnableGitSync => "Activer la sauvegarde et la synchronisation",
        Msg::DialogButtonThisComputer => "Version de cet ordinateur",
        Msg::DialogButtonRemoteVersion => "Version synchronisée",
        Msg::DialogButtonFinishMerge => "Terminer et poursuivre la synchronisation",
        Msg::DialogButtonFinishAndPush => "Terminer et envoyer",
        Msg::DialogButtonAbortMerge => "Annuler cette tentative de synchronisation",
        Msg::DialogButtonDiscard => "Abandonner",
        Msg::DialogButtonDelete => "Supprimer",
        Msg::DialogButtonReset => "Réinitialiser",
        Msg::DialogButtonRestore => "Restaurer",
        Msg::DialogButtonSave => "Enregistrer",
        Msg::DialogButtonDontSave => "Ne pas enregistrer",
        Msg::DialogButtonExitWithoutSaving => "Quitter sans enregistrer",
        Msg::DialogButtonDiscardAndCloseTabs => "Tout ignorer et fermer",
        Msg::DialogButtonKeepOpen => "Garder ouverts",
        Msg::DialogButtonDownloadAndInstall => "Télécharger et installer",
        Msg::DialogButtonDownloadUpdate => "Télécharger la mise à jour",
        Msg::DialogButtonDownloadManually => "Télécharger manuellement",
        Msg::DialogButtonLater => "Plus tard",
        Msg::DialogAboutTitle => "À propos de Markion",
        Msg::DialogMarkdownReferenceTitle => "Référence Markdown",
        Msg::DialogMarkdownReferenceTutorial => "Tutoriel Markdown Kenhuang",
        Msg::DialogAboutVersion => "Version : {0}",
        Msg::DialogAboutDescription => {
            "Un éditeur Markdown local-first construit avec Rust et GPUI."
        }
        Msg::DialogAboutProjectWebsite => "Site du projet",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => {
            "Si Markion vous est utile, un Star sur GitHub serait super. Merci !"
        }
        Msg::DialogAboutStarLink => "Star sur GitHub",
        Msg::DialogUpToDateTitle => "À jour",
        Msg::DialogUpToDateDetail => "Vous exécutez la dernière version de Markion.",
        Msg::DialogUpdateAvailableTitle => "Mise à jour disponible",
        Msg::DialogUpdateAvailableDetail => "Markion {0} est disponible.",
        Msg::DialogUpdateCheckFailedTitle => "Échec de la vérification",
        Msg::DialogUpdateCheckFailedDetail => {
            "Impossible de vérifier les mises à jour :

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "Enregistrez avant la mise à jour",
        Msg::DialogUpdateSaveFirstDetail => {
            "Enregistrez tous les documents ouverts, puis recherchez à nouveau les mises à jour."
        }
        Msg::DialogUpdateInstallFailedTitle => "Échec de la mise à jour automatique",
        Msg::DialogUpdateInstallFailedDetail => {
            "Markion n’a pas pu télécharger, vérifier ou démarrer la mise à jour :

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "Mise à jour installée",
        Msg::DialogUpdateInstalledRestartDetail => {
            "La mise à jour est installée. Redémarrez Markion pour utiliser la nouvelle version."
        }
        Msg::DialogShortcutsTitle => "Raccourcis clavier",
        Msg::DialogPreferencesTitle => "Préférences",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_FR,
        Msg::DialogRestoreTitle => "Restaurer le document non enregistré ?",
        Msg::DialogRestoreDetail => {
            "Markion a trouvé un fichier de récupération non enregistré :\n{0}"
        }
        Msg::DialogDiscardTitle => "Abandonner les modifications non enregistrées ?",
        Msg::DialogDiscardNewDetail => {
            "Créer un nouveau document sans enregistrer les modifications actuelles."
        }
        Msg::DialogDiscardOpenDetail => {
            "Ouvrir un autre document sans enregistrer les modifications actuelles."
        }
        Msg::DialogDiscardOpenTreeDetail => {
            "Ouvrir {0} sans enregistrer les modifications actuelles."
        }
        Msg::DialogExitTitle => "Enregistrer les modifications avant de quitter ?",
        Msg::DialogExitDetail => {
            "Vous avez des modifications non enregistrées dans {0} document(s)."
        }
        Msg::DialogCloseUnsavedTitle => "Enregistrer les modifications de {0} ?",
        Msg::DialogCloseUnsavedDetail => {
            "Vos modifications seront perdues si vous n'enregistrez pas."
        }
        Msg::DialogCloseTabsDirtyTitle => "Onglets non enregistrés conservés",
        Msg::DialogCloseTabsDirtyDetail => {
            "{0} onglet(s) avec des modifications non enregistrées ont été conservés ouverts. Enregistrez et fermez-les un par un, ou ignorez toutes leurs modifications maintenant."
        }
        Msg::DialogDeleteTitle => "Supprimer l'entrée sélectionnée dans l'arborescence ?",
        Msg::DialogDeleteDetail => "Supprimer {0} du disque.",
        Msg::DialogDeleteFolderRecursiveTitle => "Supprimer le dossier et tout son contenu ?",
        Msg::DialogDeleteFolderRecursiveDetail => {
            "Le dossier {0} et tout son contenu seront définitivement supprimés."
        }
        Msg::DialogResetTitle => "Réinitialiser les préférences ?",
        Msg::DialogResetDetail => {
            "Les paramètres de thème, mode concentré, mode machine à écrire, numéros de ligne, largeur d'aperçu et barre latérale seront réinitialisés."
        }
        Msg::PromptOpenMarkdown => "Ouvrir un document ou une image",
        Msg::PromptOpenFolder => "Ouvrir un dossier",
        Msg::FileTypeMarkdown => "Document Markdown",
        Msg::FileTypeStyledHtml => "Document HTML",
        Msg::FileTypePlainHtml => "Document HTML simple",
        Msg::FileTypePdf => "Document PDF",
        Msg::FileTypeLatex => "Document LaTeX",
        Msg::FileTypeDocx => "Document Word (DOCX)",
        Msg::FileTypePng => "Image PNG",
        Msg::FileTypeJpeg => "Image JPEG",
        Msg::ItemImportDocx => "Importer Word (.docx)",
        Msg::ItemCancelDocxImport => "Annuler l’import Word",
        Msg::PromptImportDocx => "Importer un document Word",
        Msg::ItemImportDocument => "Importer un document (.html / .odt / .epub)…",
        Msg::PromptImportDocument => "Importer un document HTML, ODT ou EPUB",
        Msg::FileTypeImportableDocument => "Documents importables (HTML, ODT, EPUB)",
        Msg::StatusDocImportReading => "Conversion du document…",
        Msg::StatusDocImportFailed => "Échec de l’importation : {0}",
        Msg::StatusDocImportEmpty => "Aucun texte convertible trouvé dans le document",
        Msg::PromptSaveImportedMarkdown => "Enregistrer le Markdown importé",
        Msg::StatusDocxImportReading => "Conversion du document Word…",
        Msg::StatusDocxImportCanceled => "Import Word annulé",
        Msg::StatusDocxImportFailed => "Échec de l’import Word : {0}",
        Msg::StatusDocxImportSaving => "Enregistrement du document importé…",
        Msg::StatusDocxImportSavedOpenFailed => {
            "Le fichier importé a été enregistré dans {0}, mais n’a pas pu être ouvert : {1}"
        }
        Msg::StatusDocxImportSavedWithRemnants => {
            "Fichier importé enregistré dans {0} ; des fichiers temporaires doivent être supprimés : {1}"
        }
        Msg::StatusDocxImportDestinationOpen => {
            "La destination sélectionnée est déjà ouverte : {0}"
        }
        Msg::DocxErrorRead => "Impossible de lire le fichier sélectionné : {0}",
        Msg::DocxErrorSourceTooLarge => "Le DOCX dépasse la limite source de 20 Mio",
        Msg::DocxErrorMacroEnabled => "Les documents Word avec macros ne sont pas pris en charge",
        Msg::DocxErrorEncrypted => "Les documents Word chiffrés ne sont pas pris en charge",
        Msg::DocxErrorLimitExceeded => "Le document dépasse une limite d’importation sûre",
        Msg::DocxErrorDeadline => "La conversion Word a dépassé le délai autorisé",
        Msg::DocxErrorEmpty => "Aucun contenu de document récupérable n’a été trouvé",
        Msg::DocxErrorInvalidDocument => {
            "Le fichier sélectionné n’est pas un document DOCX valide et pris en charge"
        }
        Msg::DialogDocxImportTitle => "Rapport d’import Word",
        Msg::DialogDocxImportSummary => {
            "{0} paragraphes, {1} tableaux, {2} images et {3} notes de bas de page convertis.\nDiagnostics : {4} informations, {5} changements de mise en forme, {6} pertes de contenu possibles.\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "Enregistrer en Markdown",
        Msg::DialogButtonOpenImportedDraft => "Ouvrir comme brouillon",
        Msg::DocxImportDraftTooLarge => {
            "Les images incorporées dépassent la taille maximale du brouillon. Enregistrez en Markdown pour conserver les images dans un dossier distinct."
        }
        Msg::DialogButtonContinueImport => "Continuer avec les pertes",
        Msg::DiagnosticInfo => "Information",
        Msg::DiagnosticFormattingLoss => "Changement de mise en forme",
        Msg::DiagnosticContentLoss => "Perte de contenu possible",
        Msg::DocxDiagLayoutNormalized => "La mise en page a été normalisée pour Markdown",
        Msg::DocxDiagHeadingDepthReduced => "La profondeur du titre a été réduite",
        Msg::DocxDiagNumberingNormalized => "La numérotation de la liste a été normalisée",
        Msg::DocxDiagUnsafeHyperlink => "Un lien dangereux a été omis",
        Msg::DocxDiagMissingBookmark => "Une cible de signet est absente",
        Msg::DocxDiagMergedTableHtml => "Un tableau fusionné a été conservé en HTML",
        Msg::DocxDiagComplexTableSimplified => "Un tableau complexe a été simplifié",
        Msg::DocxDiagFloatingImageNormalized => {
            "Une image flottante a été convertie en image en ligne"
        }
        Msg::DocxDiagMissingImage => "Une image est absente",
        Msg::DocxDiagUnsupportedImage => "Un format d’image n’est pas pris en charge",
        Msg::DocxDiagUnsupportedEquation => "Une équation n’a pas pu être représentée",
        Msg::DocxDiagRevisionsAccepted => "Les révisions ont été importées dans leur état accepté",
        Msg::DocxDiagAmbiguousRevision => "Une révision est ambiguë",
        Msg::DocxDiagUnsupportedContent => "Du contenu non pris en charge a été omis",
        Msg::DocxDiagExternalResourceBlocked => "Une ressource externe a été bloquée",
        Msg::DocxDiagFieldResultPreserved => {
            "Le résultat d’un champ a été conservé comme texte visible"
        }
        Msg::SummaryFilesUnit => "fichiers",
        Msg::SummaryMatchesUnit => "corresp.",
        Msg::FileTreeFilterPlaceholder => "Filtrer les fichiers",
        Msg::FileTreeFilterActive => "Filtre : {0}",
        Msg::FileTreeWorkspaceFallback => "Espace de travail",
        Msg::FileTreeMoreHidden => "... {0} de plus (filtrer pour réduire)",
        Msg::FileTreeEmptyState => "Ouvrez un fichier Markdown ou texte pour le voir ici.",
        Msg::FileTreeRecentWorkspaces => "Dossiers récents",
        Msg::FileTreeContextOpen => "Ouvrir",
        Msg::FileTreeContextOpenInNewTab => "Ouvrir dans un nouvel onglet",
        Msg::FileTreeContextCreateFile => "Nouveau fichier",
        Msg::FileTreeContextCreateFolder => "Nouveau dossier",
        Msg::FileTreeContextRename => "Renommer",
        Msg::FileTreeContextDuplicate => "Créer une copie",
        Msg::FileTreeDuplicateMarker => "copie",
        Msg::FileTreeContextDelete => "Supprimer",
        Msg::FileTreeContextShowInFileManager => "Afficher dans le gestionnaire de fichiers",
        Msg::FileTreeContextCopyPath => "Copier le chemin",
        Msg::FileTreeContextCopyRelativePath => "Copier le chemin relatif",
        Msg::FileTreeContextRefresh => "Actualiser",
        Msg::FileTreeContextFilterFiles => "Filtrer les fichiers",
        Msg::FileTreeNamePromptLabel => "Nom",
        Msg::StatusNamingEntry => "Saisissez un nom et appuyez sur Entrée (Échap pour annuler)",
        Msg::StatusNameRequired => "Le nom ne peut pas être vide",
        Msg::PrefOn => "activé",
        Msg::PrefOff => "désactivé",
        Msg::PrefSidebarHidden => "masquée",
        Msg::CustomThemeLabel => "{0} (personnalisé)",
        Msg::PrefPanelTitle => "Préférences",
        Msg::PrefPanelThemeSection => "Thème",
        Msg::PrefPanelFollowSystemAppearance => "Suivre l’apparence du système",
        Msg::PrefPanelSystemLightTheme => "Thème clair",
        Msg::PrefPanelSystemDarkTheme => "Thème sombre",
        Msg::PrefPanelLanguageSection => "Langue",
        Msg::PrefPanelOtherSection => "Autre",
        Msg::PrefPanelStartupSection => "Démarrage",
        Msg::PrefPanelStartupRestore => "Restaurer la session précédente",
        Msg::PrefPanelStartupBlank => "Document vierge",
        Msg::PrefPanelStartupFile => "Ouvrir un fichier précis…",
        Msg::PrefPanelStartupFolder => "Ouvrir un dossier précis…",
        Msg::PrefPanelStartupHint => {
            "Les modifications s’appliquent au prochain démarrage de Markion."
        }
        Msg::StatusConfiguredStartupUnavailable => {
            "Le chemin de démarrage est indisponible. Vérifiez la sélection dans Préférences → Général."
        }
        Msg::QuickOpen => "Ouverture rapide",
        Msg::QuickCommands => "Commandes",
        Msg::QuickHeadings => "Titres",
        Msg::QuickNoMatches => "Aucun résultat",
        Msg::QuickPin => "Épingler l’espace actuel",
        Msg::QuickUnpin => "Détacher l’espace",
        Msg::QuickPinned => "Épinglé",
        Msg::RememberReading => "Mémoriser les positions de lecture",
        Msg::ForgetReading => "Effacer les positions de lecture",
        Msg::ReturnToPlace => "Revenir en arrière",
        Msg::LongForm => "Écriture longue",
        Msg::Measure => "Largeur de ligne",
        Msg::OriginalWidth => "Largeur standard",
        Msg::TryStyle => "Essayer",
        Msg::WritingSample => {
            "La lumière traverse la fenêtre du premier train. 清晨，城市渐渐醒来。\nNotes du matin · 07:30"
        }
        Msg::Immersive => "Écriture immersive",
        Msg::ExitImmersive => "Quitter le mode immersif",
        Msg::FindPreference => "Rechercher un réglage",
        Msg::NoPreference => "Aucun réglage trouvé",
        Msg::PrefPanelTypographySection => "Typographie du document",
        Msg::PrefPanelAutoSaveSection => "Enregistrement automatique",
        Msg::PrefPanelGitSection => "Sauvegarde et synchronisation",
        Msg::PrefPanelGitBackgroundCheck => {
            "Rechercher les mises à jour de cet espace en arrière-plan"
        }
        Msg::PrefPanelSilentSave => "Enregistrer automatiquement vers le fichier",
        Msg::PrefPanelAutoSaveDelay => "Délai d'inactivité",
        Msg::PrefPanelEditorFontSize => "Taille de la source",
        Msg::PrefPanelRenderedFontSize => "Taille de lecture",
        Msg::PrefPanelParagraphSpacing => "Espacement des paragraphes",
        Msg::PrefPanelEditorFontFamily => "Police de la source",
        Msg::PrefPanelRenderedFontFamily => "Police de lecture",
        Msg::PrefPanelCodeFontFamily => "Police du code",
        Msg::PrefPanelFontFollowTheme => "Suivre le thème ({0})",
        Msg::PrefPanelFontFollowThemeAction => "Suivre le thème",
        Msg::PrefPanelFontChangeAction => "Modifier…",
        Msg::PrefPanelFontNotInstalled => {
            "Police non installée ; une police de secours sera utilisée"
        }
        Msg::StatusFontFamilyApplied => "{0} : {1}",
        Msg::StatusFontFamilyFollowTheme => "{0} suit le thème",
        Msg::PrefPanelFocusMode => "Mode concentré",
        Msg::PrefPanelTypewriterMode => "Mode machine à écrire",
        Msg::PrefPanelCodeLineNumbers => "Numéros de ligne de code",
        Msg::PrefCompactSpacing => "Espacement compact",
        Msg::PrefVisualSourceLines => "Lignes source en édition visuelle",
        Msg::PrefReadOutlineFollow => "Suivre le défilement en lecture",
        Msg::StatusReadingUnits => "Texte {0} · caractères CJK et mots, hors blocs de code",
        Msg::StatusSourceCounts => "Source · {0}",
        Msg::PrefPanelCodeSection => "Blocs de code",
        Msg::PrefPanelCodeTheme => "Thème de coloration du code",
        Msg::PrefPanelCodeThemeLight => "Clair",
        Msg::PrefPanelCodeThemeDark => "Sombre",
        Msg::PrefPanelCodeWrap => "Renvoyer les lignes longues",
        Msg::PrefPanelVisualCodeFolding => "Autoriser le repli du code en édition visuelle",
        Msg::PrefPanelCodeFontSize => "Taille de police du code",
        Msg::PrefPanelCodeFontFollowReading => "Suivre la taille de lecture",
        Msg::PrefPanelPreviewAdaptiveWidth => "Largeur adaptative de l'aperçu",
        Msg::PrefPanelSidebar => "Barre latérale",
        Msg::PrefPanelOutlinePosition => "Position du plan",
        Msg::PrefPanelOutlineLeft => "Gauche",
        Msg::PrefPanelOutlineRight => "Droite",
        Msg::PrefPanelSyncScroll => "Défilement synchronisé",
        Msg::PrefPanelShowHiddenFiles => "Afficher les fichiers cachés",
        Msg::PrefPanelShowCodeFiles => "Afficher les fichiers de code",
        Msg::EditorPlaceholderSource => "Commencez à écrire...",
        Msg::PrefPanelStableVisualInline => "Masquer la syntaxe en ligne",
        Msg::PrefPanelPunctuationAdjacentBold => "Gras avec ponctuation sans espace",
        Msg::VisualInlineEditLink => "Modifier le lien",
        Msg::VisualInlineEditFormula => "Modifier la formule",
        Msg::VisualInlineFormulaLabel => "Formule",
        Msg::VisualInlineEditSource => "Modifier la source",
        Msg::VisualInlineSourceLabel => "Source",
        Msg::PrefPanelOpenInCurrentTab => "Ouvrir les documents dans l'onglet actif",
        Msg::PrefPanelSingleInstance => "Utiliser une seule instance",
        Msg::PrefPanelMarkdownAutoPair => "Appariement automatique Markdown",
        Msg::PrefPanelSlashCommands => "Afficher les commandes en tapant /",
        Msg::PrefPanelSelectionToolbar => {
            "Afficher la barre de mise en forme à la sélection de texte"
        }
        Msg::PrefPanelHeadingMenu => "Menu des titres",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "Fermer",
        Msg::PrefPanelTabGeneral => "Général",
        Msg::PrefPanelTabAppearance => "Apparence",
        Msg::PrefPanelTabShortcuts => "Raccourcis",
        Msg::PrefPanelTabExport => "Exporter",
        Msg::PrefExportEngineSection => "Moteur d'export",
        Msg::PrefExportBackendBuiltin => "Générateur intégré (par défaut)",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "Vérification de pandoc…",
        Msg::PrefExportPandocFound => "pandoc détecté sur ce système",
        Msg::PrefExportPandocMissing => {
            "pandoc introuvable — les exports basculent sur le générateur intégré"
        }
        Msg::PrefExportPandocSection => "Options Pandoc",
        Msg::PrefExportPandocPath => "Chemin du programme pandoc",
        Msg::PrefExportPandocPathAuto => "Auto (PATH système)",
        Msg::PrefExportReferenceDoc => "Modèle de référence Word",
        Msg::PrefExportReferenceDocBundled => "Modèle intégré",
        Msg::PrefExportBrowseAction => "Parcourir…",
        Msg::PrefExportResetAction => "Réinitialiser",
        Msg::PrefExportPdfEngine => "Moteur PDF",
        Msg::PrefExportDocxSection => "Word (DOCX)",
        Msg::PrefExportDocxPageSize => "Taille de page",
        Msg::PrefExportDocxToc => "Table des matières (pandoc)",
        Msg::PrefExportDocxImages => "Images",
        Msg::PrefExportDocxImagesEmbed => "Incorporer les images",
        Msg::PrefExportDocxImagesText => "Exporter les images en texte",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "Taille de page",
        Msg::PrefExportPdfMargin => "Marge de page (mm)",
        Msg::PrefExportPdfToc => "Table des matières",
        Msg::PrefExportPdfPageNumbers => "Numéros de page",
        Msg::PrefExportPickPandocTitle => "Choisir le programme pandoc",
        Msg::PrefExportPickReferenceTitle => "Choisir un modèle de référence Word",
        Msg::PrefExportPickReferenceFilter => "Document Word",
        Msg::StatusExportBackendBuiltin => "L'export PDF/Word utilise le générateur intégré",
        Msg::StatusExportBackendPandoc => "L'export PDF/Word utilise pandoc",
        Msg::StatusExportPandocPathReset => "Chemin pandoc réinitialisé sur le PATH système",
        Msg::StatusExportPandocPathSet => "Chemin du programme pandoc défini sur {0}",
        Msg::StatusExportReferenceDocSet => "Modèle de référence Word défini sur {0}",
        Msg::StatusExportReferenceDocReset => {
            "Modèle de référence Word réinitialisé sur la valeur intégrée"
        }
        Msg::ShortcutCapturePrompt => "Appuyez sur les touches… (Échap annule)",
        Msg::ShortcutErrorNotAssignable => {
            "Cette touche ne peut pas être assignée. Ajoutez un modificateur ou utilisez F1–F12."
        }
        Msg::ShortcutErrorConflict => "Déjà utilisé par {0}",
        Msg::ShortcutResetAction => "Réinitialiser",
        Msg::StatusShortcutUpdated => "Raccourci défini sur {0}",
        Msg::StatusShortcutReset => "Raccourci rétabli par défaut",
        Msg::DiagramLoading => "Rendu du diagramme…",
        Msg::DiagramZoomHint => "Cliquer pour agrandir",
        Msg::DiagramUnsupported => "Ce format de diagramme n’est pas pris en charge.",
        Msg::DiagramInputTooLarge => "La source du diagramme dépasse la taille autorisée.",
        Msg::DiagramInvalidSource => "La source du diagramme est invalide.",
        Msg::DiagramUnsafeOutput => "La sortie du diagramme a été bloquée par sécurité.",
        Msg::DiagramRenderFailed => "Le rendu du diagramme a échoué.",
        Msg::MathRendering => "Rendu de la formule…",
        Msg::MathInvalid => "La formule est invalide.",
        Msg::MathTooLarge => "La formule dépasse la limite de rendu.",
        Msg::MathUnsupported => {
            "La formule utilise une notation ou des glyphes non pris en charge."
        }
        Msg::MathRenderFailed => "Le rendu de la formule a échoué.",
        Msg::EditSource => "Modifier la source",
        Msg::TitleModified => "Modifié",
        Msg::TitleSaved => "Enregistré",
        Msg::StatusSavedLocally => "Enregistré en local",
        Msg::TooltipMinimizeWindow => "Réduire",
        Msg::TooltipMaximizeWindow => "Agrandir",
        Msg::TooltipRestoreWindow => "Restaurer",
        Msg::TooltipCloseWindow => "Fermer",
    }
}

const PREFERENCES_DETAIL_FR: &str = "Thème : {0}\nMode concentré : {1}\nMode machine à écrire : {2}\nNuméros de ligne : {3}\nLargeur adaptative : {4}\nBarre latérale : {5}\nTaille de la source : {6}\nTaille de lecture : {7}\nEspacement des paragraphes : {8}\nEnregistrement auto vers le fichier : {12}\nDélai d'enregistrement auto : {13}s\n\nPréférences : {9}\nThèmes personnalisés : {10}\nThèmes installés : {11}\nInterligne: {14}%";

// ---------------------------------------------------------------------------
// German
// ---------------------------------------------------------------------------

fn de(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "Updates",
        Msg::PrefPanelAutomaticUpdateDownloads => "Updates automatisch herunterladen",
        Msg::PrefPanelUpdateCheckHint => {
            "Prüfung alle 5 Stunden. Der Neustart wartet auf Ihre Bestätigung."
        }
        Msg::PrefPanelManualUpdateHint => {
            "Prüfung alle 5 Stunden. Diese Installation erfordert einen manuellen Download im Browser."
        }
        Msg::StatusUpdateReady => "Markion {0} ist bereit — zum Aktualisieren neu starten",
        Msg::StatusUpdateInstalling => "Update wird installiert…",
        Msg::DialogUpdateReadyTitle => "Update bereit",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} wurde heruntergeladen und geprüft. Jetzt zum Installieren neu starten oder weiterarbeiten und später aktualisieren."
        }
        Msg::DialogButtonRestartAndUpdate => "Neu starten und aktualisieren",

        Msg::PrefPanelLineSpacing => "Zeilenabstand (100% = Standard)",
        Msg::StatusLineSpacing => "Zeilenabstand: {0}",
        Msg::MenuFile => "Datei",
        Msg::MenuEdit => "Bearbeiten",
        Msg::MenuView => "Ansicht",
        Msg::MenuParagraph => "Absatz",
        Msg::CompactApplicationMenu => "Anwendungsmenü",
        Msg::CompactAllMenus => "Alle Menüs",
        Msg::PrefPanelCompactInterface => "Kompakte Oberfläche",
        Msg::PrefPanelInterfaceZoom => "Oberflächenzoom",
        Msg::PrefPanelCompactTranslucency => "Durchscheinende Oberfläche",
        Msg::CompactShowSidebar => "Seitenleiste einblenden",
        Msg::CompactHideSidebar => "Seitenleiste ausblenden",
        Msg::MenuFormat => "Format",
        Msg::MenuExport => "Exportieren",
        Msg::MenuRepository => "Sicherung und Synchronisierung",
        Msg::MenuHelp => "Hilfe",
        Msg::ItemNew => "Neu",
        Msg::ItemOpen => "Öffnen",
        Msg::ItemOpenFolder => "Ordner öffnen",
        Msg::ItemOpenRecent => "Zuletzt geöffnet",
        Msg::ItemOpenRecentEmpty => "(Keine zuletzt geöffneten Dateien)",
        Msg::ItemClearRecentFiles => "Zuletzt geöffnete Dateien leeren",
        Msg::ItemSave => "Speichern",
        Msg::ItemSaveAs => "Speichern unter",
        Msg::ItemSaveToPath => "Unter neuem Pfad speichern…",
        Msg::MacSavePathHint => {
            "Vollständigen Pfad mit Dateinamen eingeben. ~/ ist als Präfix möglich. Vorhandene Dateien bleiben erhalten."
        }
        Msg::MacSavePathInvalid => "Bitte Dateinamen prüfen und einen vorhandenen Ordner angeben.",
        Msg::ItemGitSyncSetup => "Sicherung und Synchronisierung einschalten",
        Msg::ItemGitSyncNow => "Jetzt synchronisieren",
        Msg::ItemGitResolveConflict => "Notizversionen auswählen",
        Msg::ItemNewTab => "Neuer Tab",
        Msg::ItemOpenInNewTab => "In neuem Tab öffnen",
        Msg::ItemCloseTab => "Tab schließen",
        Msg::ItemNextTab => "Nächster Tab",
        Msg::ItemPrevTab => "Vorheriger Tab",
        Msg::ItemExit => "Beenden",
        Msg::ItemUndo => "Rückgängig",
        Msg::ItemRedo => "Wiederholen",
        Msg::ItemCopy => "Kopieren",
        Msg::ItemCut => "Ausschneiden",
        Msg::ItemPaste => "Einfügen",
        Msg::ItemPastePlain => "Als unformatierten Text einfügen",
        Msg::ItemSelectAll => "Alles auswählen",
        Msg::ItemPreviewCopyPlain => "Als Klartext kopieren",
        Msg::ItemPreviewCopyMarkdown => "Als Markdown kopieren",
        Msg::ItemPreviewCopyHtml => "Als HTML kopieren",
        Msg::ItemPreviewSelectAll => "Alles auswählen",
        Msg::ItemPreviewCopyLinkAddress => "Linkadresse kopieren",
        Msg::ItemCopyCode => "Kopieren",
        Msg::ItemTabClose => "Tab schließen",
        Msg::ItemTabCloseOthers => "Andere Tabs schließen",
        Msg::ItemTabCloseToTheRight => "Tabs rechts schließen",
        Msg::ItemTabRename => "Umbenennen",
        Msg::ItemTabCopyPath => "Dateipfad kopieren",
        Msg::ItemTabRevealInFileManager => "Im Dateimanager anzeigen",
        Msg::ItemToggleView => "Ansichtsmodus wechseln",
        Msg::ItemSourceSplitPreview => "Quelltext/Geteilte Vorschau",
        Msg::ItemVisualEditMode => "Visueller Bearbeitungsmodus",
        Msg::ItemReadMode => "Lesemodus",
        Msg::ItemToggleSidebar => "Seitenleiste umschalten",
        Msg::ItemFiles => "Dateien",
        Msg::ItemOutline => "Gliederung",
        Msg::ItemFocusMode => "Fokusmodus",
        Msg::ItemTypewriterMode => "Schreibmaschinenmodus",
        Msg::ItemCodeLineNumbers => "Code-Zeilennummern",
        Msg::ItemFind => "Suchen",
        Msg::ItemReplace => "Ersetzen",
        Msg::ItemFindNext => "Weitersuchen",
        Msg::ItemFindPrevious => "Rückwärtssuchen",
        Msg::ItemCycleTheme => "Design wechseln",
        Msg::ItemLanguage => "Sprache",
        Msg::ItemBold => "Fett",
        Msg::ItemItalic => "Kursiv",
        Msg::ItemInlineCode => "Inline-Code",
        Msg::ItemStrikethrough => "Durchgestrichen",
        Msg::ItemUnderline => "Unterstrichen",
        Msg::ItemInlineMath => "Inline-Formel",
        Msg::ItemSuperscript => "Hochgestellt",
        Msg::ItemSubscript => "Tiefgestellt",
        Msg::ItemClearFormatting => "Formatierung löschen",
        Msg::ShowOutlinePane => "Gliederung einblenden",
        Msg::HideOutlinePane => "Gliederung ausblenden",
        Msg::ContextTableRow => "Zeile",
        Msg::ContextTableColumn => "Spalte",
        Msg::ItemLink => "Link",
        Msg::ItemImage => "Bild",
        Msg::ItemParagraph => "Absatz",
        Msg::ItemH1 => "Ü1",
        Msg::ItemH2 => "Ü2",
        Msg::ItemH3 => "Ü3",
        Msg::ItemH4 => "Ü4",
        Msg::ItemH5 => "Ü5",
        Msg::ItemH6 => "Ü6",
        Msg::ItemBullets => "Aufzählung",
        Msg::ItemNumbers => "Nummerierung",
        Msg::ItemTask => "Aufgabe",
        Msg::ItemQuote => "Zitat",
        Msg::ItemCodeFence => "Codeblock",
        Msg::ItemFormatTable => "Tabelle formatieren",
        Msg::ItemAddTableRow => "Zeile hinzufügen",
        Msg::ItemDeleteTableRow => "Zeile löschen",
        Msg::ItemMoveRowUp => "Zeile nach oben",
        Msg::ItemMoveRowDown => "Zeile nach unten",
        Msg::ItemAddTableColumn => "Spalte hinzufügen",
        Msg::ItemDeleteTableColumn => "Spalte löschen",
        Msg::ItemExportMarkdown => "Markdown exportieren",
        Msg::ItemExportHtml => "HTML exportieren",
        Msg::ItemExportPlainHtml => "Einfaches HTML exportieren",
        Msg::ItemExportPdf => "PDF exportieren",
        Msg::ItemExportLatex => "LaTeX exportieren",
        Msg::ItemExportDocx => "DOCX exportieren",
        Msg::ItemExportPng => "PNG exportieren",
        Msg::ItemExportJpeg => "JPEG exportieren",
        Msg::ItemPublishWechat => "Veröffentlichen und exportieren (MarkNice)",
        Msg::ItemOrganizeLocalImages => "Lokale Bilder ordnen…",
        Msg::ItemPreferences => "Einstellungen",
        Msg::ItemResetPreferences => "Einstellungen zurücksetzen",
        Msg::ItemKeyboardShortcuts => "Tastenkürzel",
        Msg::ItemAboutMarkion => "Über Markion",
        Msg::ItemCheckForUpdates => "Nach Updates suchen…",
        Msg::ItemMarkdownReference => "Markdown-Referenz",
        Msg::ItemReportIssue => "Problem melden",
        Msg::ItemOnlineDocs => "Online-Dokumentation",
        Msg::EmptyDraftPrompt => "Hier schreiben…",
        Msg::ItemExamplesTemplates => "Beispiele und Vorlagen",
        Msg::ExamplesGalleryGuides => "Anleitungen",
        Msg::ExamplesGalleryTemplates => "Vorlagen",
        Msg::ExamplesGalleryClose => "Schließen",
        Msg::StatusExamplesMissing => {
            "Die mitgelieferten Beispiele fehlen. Installieren Sie Markion erneut, um assets/examples wiederherzustellen."
        }
        Msg::LabelEditor => "Editor",
        Msg::LabelPreview => "Vorschau",
        Msg::LabelFiles => "Dateien",
        Msg::LabelOutline => "Gliederung",
        Msg::LabelTable => "Tabelle",
        Msg::LabelYaml => "YAML",
        Msg::VisualTableDeleteTable => "-Tab",
        Msg::LabelImageAlt => "Alternativtext",
        Msg::LabelImageDestination => "Ziel",
        Msg::LabelImageTitle => "Titel",
        Msg::CodeLanguage => "Sprache",
        Msg::CodePlainText => "Nur Text",
        Msg::CodeLanguageHint => "Sprache suchen oder eingeben",
        Msg::CodeUseLanguage => "„{0}“ verwenden",
        Msg::SearchFind => "Suchen",
        Msg::SearchReplace => "Ersetzen",
        Msg::SearchPrev => "Zurück",
        Msg::SearchNext => "Weiter",
        Msg::SearchAll => "Alle",
        Msg::SearchLiteral => "Text",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "Schließen",
        Msg::SearchMoveGrip => "Zum Verschieben ziehen · Doppelklick zum Zurücksetzen",
        Msg::SearchMatchCase => "Groß-/Kleinschreibung",
        Msg::SearchUseRegex => "Regulärer Ausdruck",
        Msg::SearchReplaceCurrent => "Ersetzen",
        Msg::SearchReplaceAll => "Alle ersetzen",
        Msg::SearchUpdating => "Ergebnisse werden aktualisiert…",
        Msg::SearchInvalidRegex => "Ungültiger regulärer Ausdruck: {0}",
        Msg::SearchReadReplaceUnavailable => {
            "Im Lesemodus wird sichtbarer Text durchsucht; Ersetzen ist nicht verfügbar."
        }
        Msg::StatusCaseSensitiveFind => "Suche mit Groß-/Kleinschreibung",
        Msg::StatusCaseInsensitiveFind => "Suche ohne Groß-/Kleinschreibung",
        Msg::StatusReady => "Bereit",
        Msg::StatusContextBranch => "Branch {0}",
        Msg::DialogOrganizeImagesTitle => "Lokale Bilder in den Ressourcenordner kopieren?",
        Msg::DialogOrganizeImagesDetail => {
            "{0} lokale Bilder außerhalb des Vorschaubereichs werden in den Ressourcenordner des Dokuments kopiert und ihre Verweise neu geschrieben."
        }
        Msg::DialogButtonOrganize => "Ordnen",
        Msg::StatusOrganizeCompleted => {
            "{0} lokale Bilder geordnet; das Dokument ist nicht gespeichert."
        }
        Msg::StatusOrganizePartial => {
            "{0} lokale Bilder geordnet; {1} konnten nicht kopiert werden."
        }
        Msg::StatusContextCharacters => "Zeichen {0}",
        Msg::StatusContextWords => "Wörter {0}",
        Msg::StatusContextLineColumn => "Z. {0}, Sp. {1}",
        Msg::StatusRecoveryAvailable => "Wiederherstellung verfügbar",
        Msg::StatusRecoveredDocument => "Ungespeichertes Dokument wiederhergestellt",
        Msg::StatusRecoveryDiscarded => "Wiederherstellung verworfen",
        Msg::StatusWaitingFileTreeConfirm => "Warte auf Bestätigung der Dateiansicht...",
        Msg::StatusOpenCanceled => "Öffnen abgebrochen",
        Msg::StatusOpenFolderCanceled => "Ordner öffnen abgebrochen",
        Msg::StatusJumpedToHeading => "Zur Überschrift gesprungen",
        Msg::StatusNewDocument => "Neues Dokument",
        Msg::StatusOpening => "Wird geöffnet...",
        Msg::StatusImageLoading => "Bild wird geladen…",
        Msg::StatusImageActionUnavailable => "Diese Aktion ist für Bild-Tabs nicht verfügbar",
        Msg::StatusUnsupportedFile => "Nicht unterstützter Dateityp: {0}",
        Msg::StatusImageUnavailable => "Bild nicht verfügbar: {0} ({1})",
        Msg::StatusOpeningFolder => "Ordner wird geöffnet...",
        Msg::StatusChoosingSaveLocation => "Speicherort wählen. Esc zum Abbrechen.",
        Msg::MacSaveLocationHint => "⇧⌘G zum Ordner · Esc zum Abbrechen",
        Msg::StatusEditMode => "Quelltextmodus",
        Msg::StatusVisualEditMode => "Visueller Bearbeitungsmodus",
        Msg::StatusSplitPreviewMode => "Geteilter Vorschaumodus",
        Msg::StatusReadMode => "Lesemodus",
        Msg::StatusSidebarShown => "Seitenleiste eingeblendet",
        Msg::StatusSidebarHidden => "Seitenleiste ausgeblendet",
        Msg::StatusOutlineShown => "Gliederung eingeblendet",
        Msg::StatusOutlineHidden => "Gliederung ausgeblendet",
        Msg::StatusFileTreeShown => "Dateiansicht eingeblendet",
        Msg::StatusFileTreeHidden => "Dateiansicht ausgeblendet",
        Msg::StatusFilteringFiles => "Dateien werden gefiltert",
        Msg::StatusFileTreeRefreshed => "Dateiansicht aktualisiert",
        Msg::StatusFileTreeDuplicated => "Duplikat erstellt: {0}",
        Msg::StatusFileTreeDuplicateFailed => "Duplikat fehlgeschlagen: {0}",
        Msg::StatusSelectTreeEntryFirst => "Zuerst einen Eintrag in der Dateiansicht auswählen",
        Msg::StatusSaveBeforeRename => "Aktives Dokument vor dem Umbenennen speichern",
        Msg::StatusSaveBeforeMove => "Speichern Sie ungespeicherte Dokumente vor dem Verschieben",
        Msg::StatusWaitingDeleteConfirm => "Warte auf Löschbestätigung...",
        Msg::StatusDeleteCanceled => "Löschen abgebrochen",
        Msg::StatusAboutMarkion => "Über Markion",
        Msg::StatusMarkdownReference => "Markdown-Referenz",
        Msg::StatusUpdateChecking => "Suche nach Updates…",
        Msg::StatusUpdateUpToDate => "Markion ist aktuell",
        Msg::StatusUpdateAvailable => "Update verfügbar: {0}",
        Msg::StatusUpdateCheckFailed => "Update-Prüfung fehlgeschlagen: {0}",
        Msg::StatusUpdateDownloading => "Markion {0} wird heruntergeladen und geprüft…",
        Msg::StatusUpdateInstallFailed => "Automatisches Update fehlgeschlagen: {0}",
        Msg::StatusUpdateInstalledRestart => {
            "Update installiert — Markion zum Abschluss neu starten"
        }
        Msg::StatusKeyboardShortcuts => "Tastenkürzel",
        Msg::StatusUndo => "Rückgängig",
        Msg::StatusNothingToUndo => "Nichts rückgängig zu machen",
        Msg::StatusRedo => "Wiederholen",
        Msg::StatusNothingToRedo => "Nichts zu wiederholen",
        Msg::StatusNoFormattingChange => "Keine Formatierungsänderung",
        Msg::StatusNoTableAtCursor => "Keine Tabelle am Cursor",
        Msg::StatusTableAlreadyFormatted => "Tabelle bereits formatiert",
        Msg::StatusWaitingConfirm => "Warte auf Bestätigung...",
        Msg::StatusCanceled => "Abgebrochen",
        Msg::StatusExitingMarkion => "Markion wird beendet",
        Msg::StatusWaitingExitConfirm => "Warte auf Bestätigung zum Beenden...",
        Msg::StatusExitCanceled => "Beenden abgebrochen",
        Msg::StatusWaitingQuitConfirm => "Warte auf Bestätigung zum Beenden...",
        Msg::StatusEditingFindQuery => "Suchanfrage wird bearbeitet",
        Msg::StatusEditingReplacement => "Ersetzungstext wird bearbeitet",
        Msg::StatusEditing => "Bearbeitung",
        Msg::StatusIndentedSelection => "Auswahl eingerückt",
        Msg::StatusOutdentedSelection => "Einrückung der Auswahl aufgehoben",
        Msg::StatusNothingToIndent => "Nichts einzurücken",
        Msg::StatusNothingToOutdent => "Nichts auszurücken",
        Msg::StatusNoEdit => "Keine Bearbeitung",
        Msg::StatusClipboardEmpty => "Zwischenablage ist leer",
        Msg::StatusCopiedSelection => "Auswahl kopiert",
        Msg::StatusCopiedPreviewPlain => "Auswahl als Klartext kopiert",
        Msg::StatusCopiedPreviewMarkdown => "Auswahl als Markdown kopiert",
        Msg::StatusCopiedPreviewHtml => "Auswahl als HTML kopiert",
        Msg::StatusCopiedLinkAddress => "Linkadresse kopiert",
        Msg::StatusCodeCopied => "Code kopiert",
        Msg::StatusPreviewSelectedAll => "Gesamten Vorschautext ausgewählt",
        Msg::StatusNothingToCopy => "Nichts zum Kopieren ausgewählt",
        Msg::StatusCutSelection => "Auswahl ausgeschnitten",
        Msg::StatusNothingToCut => "Nichts zum Ausschneiden ausgewählt",
        Msg::StatusComposing => "Wird eingegeben",
        Msg::StatusSelectedTreeEntry => "Dateiansicht-Eintrag ausgewählt",
        Msg::StatusNoMatchSelected => "Kein Treffer ausgewählt",
        Msg::StatusReplacedCurrent => "Aktuellen Treffer ersetzt",
        Msg::StatusNoMatchesToReplace => "Keine Treffer zum Ersetzen",
        Msg::StatusFindQueryEmpty => "Suchanfrage ist leer",
        Msg::StatusNoMatches => "Keine Treffer",
        Msg::StatusFmtBold => "Fett",
        Msg::StatusFmtItalic => "Kursiv",
        Msg::StatusFmtInlineCode => "Inline-Code",
        Msg::StatusFmtLink => "Link einfügen",
        Msg::StatusFmtImage => "Bild einfügen",
        Msg::StatusFmtParagraph => "Absatz",
        Msg::StatusFmtHeading => "Überschrift {0}",
        Msg::StatusFmtBulletedList => "Aufzählungsliste",
        Msg::StatusFmtNumberedList => "Nummerierte Liste",
        Msg::StatusFmtTaskList => "Aufgabenliste",
        Msg::StatusFmtBlockQuote => "Zitatblock",
        Msg::StatusFmtCodeBlock => "Codeblock",
        Msg::StatusFmtFormatTable => "Tabelle formatieren",
        Msg::StatusFmtAddRow => "Tabellenzeile hinzufügen",
        Msg::StatusFmtDeleteRow => "Tabellenzeile löschen",
        Msg::StatusFmtMoveRowUp => "Tabellenzeile nach oben",
        Msg::StatusFmtMoveRowDown => "Tabellenzeile nach unten",
        Msg::StatusFmtAddColumn => "Tabellenspalte hinzufügen",
        Msg::StatusFmtDeleteColumn => "Tabellenspalte löschen",
        Msg::StatusFocusModeOn => "Fokusmodus ein",
        Msg::StatusFocusModeOff => "Fokusmodus aus",
        Msg::StatusTypewriterModeOn => "Schreibmaschinenmodus ein",
        Msg::StatusTypewriterModeOff => "Schreibmaschinenmodus aus",
        Msg::StatusCodeLineNumbersOn => "Code-Zeilennummern ein",
        Msg::StatusCodeLineNumbersOff => "Code-Zeilennummern aus",
        Msg::StatusRegexFind => "Regex-Suche",
        Msg::StatusLiteralFind => "Textsuche",
        Msg::StatusPreferences => "Einstellungen",
        Msg::StatusWaitingPreferenceResetConfirm => "Warte auf Bestätigung zum Zurücksetzen...",
        Msg::StatusPreferencesReset => "Einstellungen zurückgesetzt",
        Msg::StatusPreviewAdaptiveWidthOn => "Adaptive Vorschaubreite ein",
        Msg::StatusPreviewAdaptiveWidthOff => "Adaptive Vorschaubreite aus",
        Msg::StatusSyncScrollOn => "Synchrones Scrollen ein",
        Msg::StatusSyncScrollOff => "Synchrones Scrollen aus",
        Msg::StatusShowHiddenFilesOn => "Versteckte Dateien anzeigen ein",
        Msg::StatusShowHiddenFilesOff => "Versteckte Dateien anzeigen aus",
        Msg::StatusShowCodeFilesOn => "Codedateien anzeigen ein",
        Msg::StatusShowCodeFilesOff => "Codedateien anzeigen aus",
        Msg::StatusStableVisualInlineOn => "Inline-Syntax bleibt ausgeblendet",
        Msg::StatusStableVisualInlineOff => "Inline-Syntax wird beim Bearbeiten gezeigt",
        Msg::StatusOpenInCurrentTabOn => "Im aktuellen Tab öffnen ein",
        Msg::StatusOpenInCurrentTabOff => "Im aktuellen Tab öffnen aus",
        Msg::StatusMarkdownAutoPairOn => "Markdown-Autopaarung ein",
        Msg::StatusMarkdownAutoPairOff => "Markdown-Autopaarung aus",
        Msg::StatusSilentSaveOn => "Automatisch in Datei speichern ein",
        Msg::StatusSilentSaveOff => "Automatisch in Datei speichern aus (nur Wiederherstellung)",
        Msg::StatusAutoSaveDelay => "Autospeicher-Intervall: {0}s",
        Msg::StatusEditorFontSize => "Quelltext-Schriftgröße: {0}",
        Msg::StatusRenderedFontSize => "Leseschriftgröße: {0}",
        Msg::StatusParagraphSpacing => "Absatzabstand: {0}",
        Msg::StatusCodeThemeLight => "Code-Design: Hell",
        Msg::StatusCodeThemeDark => "Code-Design: Dunkel",
        Msg::StatusCodeWrapOn => "Code-Zeilenumbruch ein",
        Msg::StatusCodeWrapOff => "Code-Zeilenumbruch aus",
        Msg::StatusCodeFontSize => "Code-Schriftgröße: {0}",
        Msg::StatusCodeFontSizeFollowReading => "Code-Schriftgröße folgt nun der Lesegröße",
        Msg::StatusPreferenceResetCanceled => "Zurücksetzen der Einstellungen abgebrochen",
        Msg::StatusLanguageSet => "Sprache gesetzt",
        Msg::StatusRecentFilesCleared => "Zuletzt geöffnete Dateien geleert",
        Msg::StatusRecoveryFailed => "Wiederherstellung fehlgeschlagen: {0}",
        Msg::StatusOpened => "{0} geöffnet",
        Msg::StatusOpenFailed => "Öffnen fehlgeschlagen: {0}",
        Msg::StatusOpenedFolder => "Ordner geöffnet: {0}",
        Msg::StatusWorkspaceFolderMissing => "Ordner nicht mehr verfügbar: {0}",
        Msg::StatusOpenFolderFailed => "Ordner öffnen fehlgeschlagen: {0}",
        Msg::StatusAutoSaved => "{0} automatisch gespeichert",
        Msg::StatusRecoverySaved => "{0} für Wiederherstellung gespeichert",
        Msg::StatusAutoSaveFailed => "Automatisches Speichern fehlgeschlagen: {0}",
        Msg::StatusFindFailed => "Suche fehlgeschlagen: {0}",
        Msg::StatusPreferencesSaveFailed => "Speichern der Einstellungen fehlgeschlagen: {0}",
        Msg::StatusSampleThemeSaveFailed => "Speichern des Beispiel-Designs fehlgeschlagen: {0}",
        Msg::StatusSaved => "{0} gespeichert",
        Msg::StatusSaveFailed => "Speichern fehlgeschlagen: {0}",
        Msg::StatusGitSyncRunning => "Notizen werden synchronisiert…",
        Msg::StatusGitSyncComplete => "Sicherung und Synchronisierung abgeschlossen",
        Msg::StatusGitSyncFailed => "Sicherung und Synchronisierung erfordern eine Aktion: {0}",
        Msg::StatusGitSyncNotConfigured => {
            "Sicherung und Synchronisierung sind für diesen Arbeitsbereich aus"
        }
        Msg::StatusGitSyncConfigured => "Sicherung und Synchronisierung sind für {0} bereit",
        Msg::StatusGitIncoming => "{0} eingehende Aktualisierungen sind bereit",
        Msg::StatusGitAuthenticationPaused => {
            "Hintergrundprüfungen pausieren bis zur erneuten Verbindung"
        }
        Msg::StatusGitWorkspaceUpdating => {
            "Nicht gespeichert. Nach der Synchronisierung erneut versuchen oder einen anderen Ordner wählen."
        }
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\nBranch: {1}\nAktuelle Git-Änderungen: {2}\n\nVerfolgte Dateien sowie neue Markdown-, Text- und unterstützte Bilddateien werden einbezogen. Versteckte Dateien, Symlinks, verschachtelte Repositorys und andere Binärdateien erfordern eine Prüfung."
        }
        Msg::DialogGitConflictDetail => {
            "Wählen Sie die Version für {0}. Nach dem Lösen aller Konflikte können Sie den Merge abschließen."
        }
        Msg::StatusSaveCanceled => "Speichern abgebrochen",
        Msg::StatusExportCanceled => "Export abgebrochen",
        Msg::StatusChoosingExportLocation => "Exportziel für .{0} wählen...",
        Msg::StatusFetchingExportImages => "Remote-Bilder für den Export werden abgerufen…",
        Msg::StatusExported => "{0} exportiert",
        Msg::StatusExportedEngine => "{0} exportiert (pandoc-Engine)",
        Msg::StatusExportedBuiltin => "{0} exportiert (integrierter Konverter)",
        Msg::StatusExportedBuiltinPandocMissing => {
            "{0} exportiert (integrierter Konverter — pandoc nicht gefunden; installiere pandoc für bessere Ausgabe)"
        }
        Msg::StatusExportedBuiltinConversionFailed => {
            "{0} exportiert (integrierter Konverter — pandoc-Konvertierung fehlgeschlagen)"
        }
        Msg::StatusExportFailed => "Export fehlgeschlagen: {0}",
        Msg::StatusPublishingOpening => "Lokaler WeChat-Veröffentlichungsbereich wird geöffnet…",
        Msg::StatusOrganizeRequiresSave => {
            "Speichern Sie das Dokument, bevor Sie lokale Bilder ordnen."
        }
        Msg::StatusOrganizeNothingToDo => "Keine lokalen Bilder zu ordnen.",
        Msg::StatusOrganizeWaitingConfirm => "Warte auf Bestätigung zum Ordnen lokaler Bilder…",
        Msg::StatusOrganizeCanceled => "Ordnen lokaler Bilder abgebrochen.",
        Msg::StatusPublishingOpened => "Lokaler WeChat-Veröffentlichungsbereich geöffnet",
        Msg::StatusPublishSetupFailed => {
            "Einrichten des Veröffentlichungsbereichs fehlgeschlagen: {0}"
        }
        Msg::StatusPublishLaunchFailed => "Standardbrowser konnte nicht geöffnet werden: {0}",
        Msg::StatusCreated => "{0} erstellt",
        Msg::StatusCreateFileFailed => "Dateierstellung fehlgeschlagen: {0}",
        Msg::StatusCreateFolderFailed => "Ordnererstellung fehlgeschlagen: {0}",
        Msg::StatusRenamedTo => "Umbenannt in {0}",
        Msg::StatusRenameFailed => "Umbenennen fehlgeschlagen: {0}",
        Msg::StatusDeleted => "{0} gelöscht",
        Msg::StatusDeleteFailed => "Löschen fehlgeschlagen: {0}",
        Msg::StatusShownInFileManager => "Im Dateimanager angezeigt: {0}",
        Msg::StatusCopiedPath => "Pfad kopiert: {0}",
        Msg::StatusCopiedRelativePath => "Relativer Pfad kopiert: {0}",
        Msg::StatusCopyPathFailed => "Pfad konnte nicht kopiert werden: {0}",
        Msg::StatusMovedTo => "Verschoben nach {0}",
        Msg::StatusMoveFailed => "Verschieben fehlgeschlagen: {0}",
        Msg::StatusMoveNameCollision => "Ein Eintrag namens {0} existiert bereits im Ziel",
        Msg::StatusMoveInvalid => "Dieses Ziel kann den Eintrag nicht aufnehmen",
        Msg::StatusShowInFileManagerFailed => "Anzeige im Dateimanager fehlgeschlagen: {0}",
        Msg::StatusTheme => "Design: {0}",
        Msg::StatusSystemLightTheme => "Helles Design: {0}",
        Msg::StatusSystemDarkTheme => "Dunkles Design: {0}",
        Msg::StatusMatches => "{0} Treffer",
        Msg::StatusReplaceFailed => "Ersetzen fehlgeschlagen: {0}",
        Msg::StatusReplacedMatches => "{0} Treffer ersetzt",
        Msg::StatusMatchPosition => "Treffer {0} von {1} bei {2}:{3}",
        Msg::StatusFilesVisible => "{0} Dateien sichtbar",
        Msg::StatusFileMatches => "{0} Dateitreffer",
        Msg::DialogButtonOk => "OK",
        Msg::DialogButtonCancel => "Abbrechen",
        Msg::DialogButtonEnableGitSync => "Sicherung und Synchronisierung einschalten",
        Msg::DialogButtonThisComputer => "Version dieses Computers",
        Msg::DialogButtonRemoteVersion => "Synchronisierte Version",
        Msg::DialogButtonFinishMerge => "Abschließen und Synchronisierung fortsetzen",
        Msg::DialogButtonFinishAndPush => "Abschließen und hochladen",
        Msg::DialogButtonAbortMerge => "Diesen Synchronisierungsversuch rückgängig machen",
        Msg::DialogButtonDiscard => "Verwerfen",
        Msg::DialogButtonDelete => "Löschen",
        Msg::DialogButtonReset => "Zurücksetzen",
        Msg::DialogButtonRestore => "Wiederherstellen",
        Msg::DialogButtonSave => "Speichern",
        Msg::DialogButtonDontSave => "Nicht speichern",
        Msg::DialogButtonExitWithoutSaving => "Ohne Speichern beenden",
        Msg::DialogButtonDiscardAndCloseTabs => "Alle verwerfen und schließen",
        Msg::DialogButtonKeepOpen => "Offen lassen",
        Msg::DialogButtonDownloadAndInstall => "Herunterladen und installieren",
        Msg::DialogButtonDownloadUpdate => "Update herunterladen",
        Msg::DialogButtonDownloadManually => "Manuell herunterladen",
        Msg::DialogButtonLater => "Später",
        Msg::DialogAboutTitle => "Über Markion",
        Msg::DialogMarkdownReferenceTitle => "Markdown-Referenz",
        Msg::DialogMarkdownReferenceTutorial => "Kenhuang Markdown-Tutorial",
        Msg::DialogAboutVersion => "Version: {0}",
        Msg::DialogAboutDescription => {
            "Ein lokal-first Markdown-Editor, entwickelt mit Rust und GPUI."
        }
        Msg::DialogAboutProjectWebsite => "Projektwebsite",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => {
            "Wenn Markion Ihnen hilft, geben Sie uns gerne einen Star auf GitHub. Danke!"
        }
        Msg::DialogAboutStarLink => "Star auf GitHub",
        Msg::DialogUpToDateTitle => "Aktuell",
        Msg::DialogUpToDateDetail => "Sie verwenden die neueste Version von Markion.",
        Msg::DialogUpdateAvailableTitle => "Update verfügbar",
        Msg::DialogUpdateAvailableDetail => "Markion {0} ist verfügbar.",
        Msg::DialogUpdateCheckFailedTitle => "Update-Prüfung fehlgeschlagen",
        Msg::DialogUpdateCheckFailedDetail => {
            "Update-Prüfung nicht möglich:

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "Änderungen vor dem Update speichern",
        Msg::DialogUpdateSaveFirstDetail => {
            "Speichern Sie alle geöffneten Dokumente und suchen Sie dann erneut nach Updates."
        }
        Msg::DialogUpdateInstallFailedTitle => "Automatisches Update fehlgeschlagen",
        Msg::DialogUpdateInstallFailedDetail => {
            "Markion konnte das Update nicht herunterladen, prüfen oder starten:

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "Update installiert",
        Msg::DialogUpdateInstalledRestartDetail => {
            "Das Update ist installiert. Starten Sie Markion neu, um die neue Version zu verwenden."
        }
        Msg::DialogShortcutsTitle => "Tastenkürzel",
        Msg::DialogPreferencesTitle => "Einstellungen",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_DE,
        Msg::DialogRestoreTitle => "Ungespeichertes Dokument wiederherstellen?",
        Msg::DialogRestoreDetail => {
            "Markion hat eine ungespeicherte Wiederherstellungsdatei gefunden:\n{0}"
        }
        Msg::DialogDiscardTitle => "Ungespeicherte Änderungen verwerfen?",
        Msg::DialogDiscardNewDetail => {
            "Ein neues Dokument erstellen, ohne die aktuellen Änderungen zu speichern."
        }
        Msg::DialogDiscardOpenDetail => {
            "Ein anderes Dokument öffnen, ohne die aktuellen Änderungen zu speichern."
        }
        Msg::DialogDiscardOpenTreeDetail => {
            "{0} öffnen, ohne die aktuellen Änderungen zu speichern."
        }
        Msg::DialogExitTitle => "Änderungen vor dem Beenden speichern?",
        Msg::DialogExitDetail => "Sie haben ungespeicherte Änderungen in {0} Dokument(en).",
        Msg::DialogCloseUnsavedTitle => "Änderungen an {0} speichern?",
        Msg::DialogCloseUnsavedDetail => {
            "Ihre Änderungen gehen verloren, wenn Sie nicht speichern."
        }
        Msg::DialogCloseTabsDirtyTitle => "Ungespeicherte Tabs offengehalten",
        Msg::DialogCloseTabsDirtyDetail => {
            "{0} Tab(s) mit ungespeicherten Änderungen wurden offengehalten. Speichern und schließen Sie sie einzeln, oder verwerfen Sie jetzt alle ihre Änderungen."
        }
        Msg::DialogDeleteTitle => "Ausgewählten Dateiansicht-Eintrag löschen?",
        Msg::DialogDeleteDetail => "{0} vom Datenträger löschen.",
        Msg::DialogDeleteFolderRecursiveTitle => "Ordner und gesamten Inhalt löschen?",
        Msg::DialogDeleteFolderRecursiveDetail => {
            "Der Ordner {0} und sein gesamter Inhalt werden endgültig gelöscht."
        }
        Msg::DialogResetTitle => "Einstellungen zurücksetzen?",
        Msg::DialogResetDetail => {
            "Design, Fokusmodus, Schreibmaschinenmodus, Zeilennummern, Vorschaubreite und Seitenleiste werden auf die Standardwerte zurückgesetzt."
        }
        Msg::PromptOpenMarkdown => "Dokument oder Bild öffnen",
        Msg::PromptOpenFolder => "Ordner öffnen",
        Msg::FileTypeMarkdown => "Markdown-Dokument",
        Msg::FileTypeStyledHtml => "HTML-Dokument",
        Msg::FileTypePlainHtml => "Einfaches HTML-Dokument",
        Msg::FileTypePdf => "PDF-Dokument",
        Msg::FileTypeLatex => "LaTeX-Dokument",
        Msg::FileTypeDocx => "Word-Dokument (DOCX)",
        Msg::FileTypePng => "PNG-Bild",
        Msg::FileTypeJpeg => "JPEG-Bild",
        Msg::ItemImportDocx => "Word (.docx) importieren",
        Msg::ItemCancelDocxImport => "Word-Import abbrechen",
        Msg::PromptImportDocx => "Word-Dokument importieren",
        Msg::ItemImportDocument => "Dokument importieren (.html / .odt / .epub)…",
        Msg::PromptImportDocument => "HTML-, ODT- oder EPUB-Dokument importieren",
        Msg::FileTypeImportableDocument => "Importierbare Dokumente (HTML, ODT, EPUB)",
        Msg::StatusDocImportReading => "Dokument wird konvertiert…",
        Msg::StatusDocImportFailed => "Import fehlgeschlagen: {0}",
        Msg::StatusDocImportEmpty => "Kein konvertierbarer Text im Dokument gefunden",
        Msg::PromptSaveImportedMarkdown => "Importiertes Markdown speichern",
        Msg::StatusDocxImportReading => "Word-Dokument wird konvertiert…",
        Msg::StatusDocxImportCanceled => "Word-Import abgebrochen",
        Msg::StatusDocxImportFailed => "Word-Import fehlgeschlagen: {0}",
        Msg::StatusDocxImportSaving => "Importiertes Dokument wird gespeichert…",
        Msg::StatusDocxImportSavedOpenFailed => {
            "Die importierte Datei wurde unter {0} gespeichert, konnte aber nicht geöffnet werden: {1}"
        }
        Msg::StatusDocxImportSavedWithRemnants => {
            "Importierte Datei unter {0} gespeichert; temporäre Dateien müssen bereinigt werden: {1}"
        }
        Msg::StatusDocxImportDestinationOpen => "Das gewählte Ziel ist bereits geöffnet: {0}",
        Msg::DocxErrorRead => "Die ausgewählte Datei konnte nicht gelesen werden: {0}",
        Msg::DocxErrorSourceTooLarge => "Die DOCX-Datei überschreitet das Quelllimit von 20 MiB",
        Msg::DocxErrorMacroEnabled => "Word-Dokumente mit Makros werden nicht unterstützt",
        Msg::DocxErrorEncrypted => "Verschlüsselte Word-Dokumente werden nicht unterstützt",
        Msg::DocxErrorLimitExceeded => "Das Dokument überschreitet ein sicheres Importlimit",
        Msg::DocxErrorDeadline => "Die Word-Konvertierung hat das Zeitlimit überschritten",
        Msg::DocxErrorEmpty => "Es wurden keine wiederherstellbaren Dokumentinhalte gefunden",
        Msg::DocxErrorInvalidDocument => {
            "Die ausgewählte Datei ist kein gültiges unterstütztes DOCX-Dokument"
        }
        Msg::DialogDocxImportTitle => "Word-Importbericht",
        Msg::DialogDocxImportSummary => {
            "{0} Absätze, {1} Tabellen, {2} Bilder und {3} Fußnoten konvertiert.\nDiagnose: {4} Hinweise, {5} Formatänderungen, {6} mögliche Inhaltsverluste.\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "Als Markdown speichern",
        Msg::DialogButtonOpenImportedDraft => "Als Entwurf öffnen",
        Msg::DocxImportDraftTooLarge => {
            "Die eingebetteten Bilder überschreiten die Größenbegrenzung für Entwürfe. Beim Speichern als Markdown werden die Bilder in einem eigenen Ordner abgelegt."
        }
        Msg::DialogButtonContinueImport => "Mit Inhaltsverlust fortfahren",
        Msg::DiagnosticInfo => "Hinweis",
        Msg::DiagnosticFormattingLoss => "Formatänderung",
        Msg::DiagnosticContentLoss => "Möglicher Inhaltsverlust",
        Msg::DocxDiagLayoutNormalized => "Das Seitenlayout wurde für Markdown normalisiert",
        Msg::DocxDiagHeadingDepthReduced => "Die Überschriftentiefe wurde reduziert",
        Msg::DocxDiagNumberingNormalized => "Die Listennummerierung wurde normalisiert",
        Msg::DocxDiagUnsafeHyperlink => "Ein unsicherer Link wurde ausgelassen",
        Msg::DocxDiagMissingBookmark => "Ein Lesezeichenziel fehlt",
        Msg::DocxDiagMergedTableHtml => "Eine verbundene Tabelle wurde als HTML erhalten",
        Msg::DocxDiagComplexTableSimplified => "Eine komplexe Tabelle wurde vereinfacht",
        Msg::DocxDiagFloatingImageNormalized => {
            "Ein schwebendes Bild wurde in ein Inline-Bild umgewandelt"
        }
        Msg::DocxDiagMissingImage => "Ein Bild fehlt",
        Msg::DocxDiagUnsupportedImage => "Ein Bildformat wird nicht unterstützt",
        Msg::DocxDiagUnsupportedEquation => "Eine Gleichung konnte nicht dargestellt werden",
        Msg::DocxDiagRevisionsAccepted => "Änderungen wurden als angenommene Ansicht importiert",
        Msg::DocxDiagAmbiguousRevision => "Eine Änderung ist mehrdeutig",
        Msg::DocxDiagUnsupportedContent => "Nicht unterstützter Dokumentinhalt wurde ausgelassen",
        Msg::DocxDiagExternalResourceBlocked => "Eine externe Ressource wurde blockiert",
        Msg::DocxDiagFieldResultPreserved => "Ein Feldergebnis wurde als sichtbarer Text erhalten",
        Msg::SummaryFilesUnit => "Dateien",
        Msg::SummaryMatchesUnit => "Treffer",
        Msg::FileTreeFilterPlaceholder => "Dateien filtern",
        Msg::FileTreeFilterActive => "Filter: {0}",
        Msg::FileTreeWorkspaceFallback => "Arbeitsbereich",
        Msg::FileTreeMoreHidden => "... {0} weitere (Filtern zum Eingrenzen)",
        Msg::FileTreeEmptyState => "Öffne eine Markdown- oder Textdatei, um sie hier anzuzeigen.",
        Msg::FileTreeRecentWorkspaces => "Zuletzt verwendete Ordner",
        Msg::FileTreeContextOpen => "Öffnen",
        Msg::FileTreeContextOpenInNewTab => "In neuem Tab öffnen",
        Msg::FileTreeContextCreateFile => "Neue Datei",
        Msg::FileTreeContextCreateFolder => "Neuer Ordner",
        Msg::FileTreeContextRename => "Umbenennen",
        Msg::FileTreeContextDuplicate => "Duplikat erstellen",
        Msg::FileTreeDuplicateMarker => "Kopie",
        Msg::FileTreeContextDelete => "Löschen",
        Msg::FileTreeContextShowInFileManager => "Im Dateimanager anzeigen",
        Msg::FileTreeContextCopyPath => "Pfad kopieren",
        Msg::FileTreeContextCopyRelativePath => "Relativen Pfad kopieren",
        Msg::FileTreeContextRefresh => "Aktualisieren",
        Msg::FileTreeContextFilterFiles => "Dateien filtern",
        Msg::FileTreeNamePromptLabel => "Name",
        Msg::StatusNamingEntry => "Namen eingeben und Eingabetaste drücken (Esc zum Abbrechen)",
        Msg::StatusNameRequired => "Name darf nicht leer sein",
        Msg::PrefOn => "ein",
        Msg::PrefOff => "aus",
        Msg::PrefSidebarHidden => "ausgeblendet",
        Msg::CustomThemeLabel => "{0} (benutzerdefiniert)",
        Msg::PrefPanelTitle => "Einstellungen",
        Msg::PrefPanelThemeSection => "Design",
        Msg::PrefPanelFollowSystemAppearance => "Systemdarstellung übernehmen",
        Msg::PrefPanelSystemLightTheme => "Helles Design",
        Msg::PrefPanelSystemDarkTheme => "Dunkles Design",
        Msg::PrefPanelLanguageSection => "Sprache",
        Msg::PrefPanelOtherSection => "Sonstiges",
        Msg::PrefPanelStartupSection => "Start",
        Msg::PrefPanelStartupRestore => "Vorherige Sitzung wiederherstellen",
        Msg::PrefPanelStartupBlank => "Leeres Dokument",
        Msg::PrefPanelStartupFile => "Bestimmte Datei öffnen…",
        Msg::PrefPanelStartupFolder => "Bestimmten Ordner öffnen…",
        Msg::PrefPanelStartupHint => {
            "Änderungen werden beim nächsten Start von Markion angewendet."
        }
        Msg::StatusConfiguredStartupUnavailable => {
            "Der Startpfad ist nicht verfügbar. Prüfen Sie die Auswahl unter Einstellungen → Allgemein."
        }
        Msg::QuickOpen => "Schnell öffnen",
        Msg::QuickCommands => "Befehle",
        Msg::QuickHeadings => "Überschriften",
        Msg::QuickNoMatches => "Keine Treffer",
        Msg::QuickPin => "Arbeitsbereich anheften",
        Msg::QuickUnpin => "Anheftung lösen",
        Msg::QuickPinned => "Angeheftet",
        Msg::RememberReading => "Lesepositionen merken",
        Msg::ForgetReading => "Lesepositionen löschen",
        Msg::ReturnToPlace => "Zurück",
        Msg::LongForm => "Lange Texte",
        Msg::Measure => "Zeilenbreite",
        Msg::OriginalWidth => "Standardbreite",
        Msg::TryStyle => "Ausprobieren",
        Msg::WritingSample => {
            "Der erste Zug fährt über den Fluss. 清晨的阳光落在车窗上，城市渐渐醒来。\nMorgennotizen · 07:30"
        }
        Msg::Immersive => "Ungestört schreiben",
        Msg::ExitImmersive => "Schreibmodus verlassen",
        Msg::FindPreference => "Einstellungen suchen",
        Msg::NoPreference => "Keine passenden Einstellungen",
        Msg::PrefPanelTypographySection => "Dokumenttypografie",
        Msg::PrefPanelAutoSaveSection => "Automatisches Speichern",
        Msg::PrefPanelGitSection => "Sicherung und Synchronisierung",
        Msg::PrefPanelGitBackgroundCheck => {
            "Diesen Arbeitsbereich im Hintergrund auf Updates prüfen"
        }
        Msg::PrefPanelSilentSave => "Automatisch in Datei speichern",
        Msg::PrefPanelAutoSaveDelay => "Leerlaufintervall",
        Msg::PrefPanelEditorFontSize => "Quelltext-Schriftgröße",
        Msg::PrefPanelRenderedFontSize => "Leseschriftgröße",
        Msg::PrefPanelParagraphSpacing => "Absatzabstand",
        Msg::PrefPanelEditorFontFamily => "Quellschrift",
        Msg::PrefPanelRenderedFontFamily => "Leseschrift",
        Msg::PrefPanelCodeFontFamily => "Codeschrift",
        Msg::PrefPanelFontFollowTheme => "Design folgen ({0})",
        Msg::PrefPanelFontFollowThemeAction => "Design folgen",
        Msg::PrefPanelFontChangeAction => "Ändern…",
        Msg::PrefPanelFontNotInstalled => {
            "Schrift ist nicht installiert; eine Ersatzschrift wird verwendet"
        }
        Msg::StatusFontFamilyApplied => "{0}: {1}",
        Msg::StatusFontFamilyFollowTheme => "{0} folgt dem Design",
        Msg::PrefPanelFocusMode => "Fokusmodus",
        Msg::PrefPanelTypewriterMode => "Schreibmaschinenmodus",
        Msg::PrefPanelCodeLineNumbers => "Code-Zeilennummern",
        Msg::PrefCompactSpacing => "Kompakte Abstände",
        Msg::PrefVisualSourceLines => "Quellzeilen im visuellen Editor",
        Msg::PrefReadOutlineFollow => "Gliederung folgt beim Lesen",
        Msg::StatusReadingUnits => "Text {0} · CJK-Zeichen und Wörter ohne Codeblöcke",
        Msg::StatusSourceCounts => "Text · {0}",
        Msg::PrefPanelCodeSection => "Codeblöcke",
        Msg::PrefPanelCodeTheme => "Code-Hervorhebungsthema",
        Msg::PrefPanelCodeThemeLight => "Hell",
        Msg::PrefPanelCodeThemeDark => "Dunkel",
        Msg::PrefPanelCodeWrap => "Lange Zeilen umbrechen",
        Msg::PrefPanelVisualCodeFolding => "Code im visuellen Editor einklappen können",
        Msg::PrefPanelCodeFontSize => "Code-Schriftgröße",
        Msg::PrefPanelCodeFontFollowReading => "Lesegröße folgen",
        Msg::PrefPanelPreviewAdaptiveWidth => "Adaptive Vorschaubreite",
        Msg::PrefPanelSidebar => "Seitenleiste",
        Msg::PrefPanelOutlinePosition => "Gliederungsposition",
        Msg::PrefPanelOutlineLeft => "Links",
        Msg::PrefPanelOutlineRight => "Rechts",
        Msg::PrefPanelSyncScroll => "Synchrones Scrollen",
        Msg::PrefPanelShowHiddenFiles => "Versteckte Dateien anzeigen",
        Msg::PrefPanelShowCodeFiles => "Codedateien anzeigen",
        Msg::EditorPlaceholderSource => "Eingabe beginnen...",
        Msg::PrefPanelStableVisualInline => "Inline-Syntax beim Bearbeiten ausblenden",
        Msg::VisualInlineEditLink => "Link bearbeiten",
        Msg::VisualInlineEditFormula => "Formel bearbeiten",
        Msg::VisualInlineFormulaLabel => "Formel",
        Msg::VisualInlineEditSource => "Quelle bearbeiten",
        Msg::VisualInlineSourceLabel => "Quelle",
        Msg::PrefPanelOpenInCurrentTab => "Dokumente im aktuellen Tab öffnen",
        Msg::PrefPanelSingleInstance => "Nur eine Instanz verwenden",
        Msg::PrefPanelMarkdownAutoPair => "Markdown-Autopaarung",
        Msg::PrefPanelSlashCommands => "Schnellbefehle bei Eingabe von / anzeigen",
        Msg::PrefPanelSelectionToolbar => "Formatierungsleiste bei Textauswahl anzeigen",
        Msg::PrefPanelPunctuationAdjacentBold => "Fett mit Satzzeichen (ohne Leerzeichen)",
        Msg::PrefPanelHeadingMenu => "Überschriftenmenü",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "Schließen",
        Msg::PrefPanelTabGeneral => "Allgemein",
        Msg::PrefPanelTabAppearance => "Darstellung",
        Msg::PrefPanelTabShortcuts => "Tastenkürzel",
        Msg::PrefPanelTabExport => "Exportieren",
        Msg::PrefExportEngineSection => "Export-Engine",
        Msg::PrefExportBackendBuiltin => "Eingebauter Writer (Standard)",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "pandoc-Verfügbarkeit wird geprüft…",
        Msg::PrefExportPandocFound => "pandoc auf diesem System gefunden",
        Msg::PrefExportPandocMissing => {
            "pandoc nicht gefunden — Exporte greifen auf den eingebauten Writer zurück"
        }
        Msg::PrefExportPandocSection => "Pandoc-Optionen",
        Msg::PrefExportPandocPath => "Pfad zum pandoc-Programm",
        Msg::PrefExportPandocPathAuto => "Automatisch (System-PATH)",
        Msg::PrefExportReferenceDoc => "Word-Referenzvorlage",
        Msg::PrefExportReferenceDocBundled => "Mitgelieferte Vorlage",
        Msg::PrefExportBrowseAction => "Durchsuchen…",
        Msg::PrefExportResetAction => "Zurücksetzen",
        Msg::PrefExportPdfEngine => "PDF-Engine",
        Msg::PrefExportDocxSection => "Word (DOCX)",
        Msg::PrefExportDocxPageSize => "Seitengröße",
        Msg::PrefExportDocxToc => "Inhaltsverzeichnis (pandoc)",
        Msg::PrefExportDocxImages => "Bilder",
        Msg::PrefExportDocxImagesEmbed => "Bilder einbetten",
        Msg::PrefExportDocxImagesText => "Bilder als Text exportieren",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "Seitengröße",
        Msg::PrefExportPdfMargin => "Seitenrand (mm)",
        Msg::PrefExportPdfToc => "Inhaltsverzeichnis",
        Msg::PrefExportPdfPageNumbers => "Seitenzahlen",
        Msg::PrefExportPickPandocTitle => "pandoc-Programm auswählen",
        Msg::PrefExportPickReferenceTitle => "Word-Referenzvorlage auswählen",
        Msg::PrefExportPickReferenceFilter => "Word-Dokument",
        Msg::StatusExportBackendBuiltin => "PDF/Word-Export verwendet den eingebauten Writer",
        Msg::StatusExportBackendPandoc => "PDF/Word-Export verwendet pandoc",
        Msg::StatusExportPandocPathReset => "pandoc-Pfad auf den System-PATH zurückgesetzt",
        Msg::StatusExportPandocPathSet => "pandoc-Programmpfad auf {0} gesetzt",
        Msg::StatusExportReferenceDocSet => "Word-Referenzvorlage auf {0} gesetzt",
        Msg::StatusExportReferenceDocReset => {
            "Word-Referenzvorlage auf die mitgelieferte Standardvorlage zurückgesetzt"
        }
        Msg::ShortcutCapturePrompt => "Tasten drücken… (Esc bricht ab)",
        Msg::ShortcutErrorNotAssignable => {
            "Diese Taste kann nicht zugewiesen werden. Modifikator hinzufügen oder F1–F12 nutzen."
        }
        Msg::ShortcutErrorConflict => "Bereits von {0} verwendet",
        Msg::ShortcutResetAction => "Zurücksetzen",
        Msg::StatusShortcutUpdated => "Tastenkürzel auf {0} gesetzt",
        Msg::StatusShortcutReset => "Tastenkürzel auf Standard zurückgesetzt",
        Msg::DiagramLoading => "Diagramm wird gerendert…",
        Msg::DiagramZoomHint => "Zum Vergrößern klicken",
        Msg::DiagramUnsupported => "Dieses Diagrammformat wird nicht unterstützt.",
        Msg::DiagramInputTooLarge => "Der Diagrammquelltext überschreitet die Größenbegrenzung.",
        Msg::DiagramInvalidSource => "Der Diagrammquelltext ist ungültig.",
        Msg::DiagramUnsafeOutput => "Die Diagrammausgabe wurde aus Sicherheitsgründen blockiert.",
        Msg::DiagramRenderFailed => "Das Rendern des Diagramms ist fehlgeschlagen.",
        Msg::MathRendering => "Formel wird gerendert…",
        Msg::MathInvalid => "Die Formel ist ungültig.",
        Msg::MathTooLarge => "Die Formel überschreitet die Rendergrößenbegrenzung.",
        Msg::MathUnsupported => {
            "Die Formel verwendet eine nicht unterstützte Notation oder Glyphe."
        }
        Msg::MathRenderFailed => "Das Rendern der Formel ist fehlgeschlagen.",
        Msg::EditSource => "Quelle bearbeiten",
        Msg::TitleModified => "Geändert",
        Msg::TitleSaved => "Gespeichert",
        Msg::StatusSavedLocally => "Lokal gespeichert",
        Msg::TooltipMinimizeWindow => "Minimieren",
        Msg::TooltipMaximizeWindow => "Maximieren",
        Msg::TooltipRestoreWindow => "Wiederherstellen",
        Msg::TooltipCloseWindow => "Schließen",
    }
}

const PREFERENCES_DETAIL_DE: &str = "Design: {0}\nFokusmodus: {1}\nSchreibmaschinenmodus: {2}\nZeilennummern: {3}\nAdaptive Vorschaubreite: {4}\nSeitenleiste: {5}\nQuelltext-Schriftgröße: {6}\nLeseschriftgröße: {7}\nAbsatzabstand: {8}\nAutomatisch in Datei speichern: {12}\nAutospeicher-Intervall: {13}s\n\nEinstellungen: {9}\nBenutzerdefinierte Designs: {10}\nInstallierte Designs: {11}\nZeilenabstand: {14}%";

// ---------------------------------------------------------------------------
// Spanish
// ---------------------------------------------------------------------------

fn es(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "Actualizaciones",
        Msg::PrefPanelAutomaticUpdateDownloads => "Descargar actualizaciones automáticamente",
        Msg::PrefPanelUpdateCheckHint => {
            "Se comprueba cada 5 horas. El reinicio requiere tu confirmación."
        }
        Msg::PrefPanelManualUpdateHint => {
            "Se comprueba cada 5 horas. Esta instalación requiere descargar la actualización manualmente en el navegador."
        }
        Msg::StatusUpdateReady => "Markion {0} está listo — reinicia para actualizar",
        Msg::StatusUpdateInstalling => "Instalando actualización…",
        Msg::DialogUpdateReadyTitle => "Actualización lista",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} se ha descargado y verificado. Reinicia para instalarlo o sigue trabajando y actualiza más tarde."
        }
        Msg::DialogButtonRestartAndUpdate => "Reiniciar y actualizar",

        Msg::PrefPanelLineSpacing => "Interlineado (100% = predeterminado)",
        Msg::StatusLineSpacing => "Interlineado: {0}",
        Msg::MenuFile => "Archivo",
        Msg::MenuEdit => "Edición",
        Msg::MenuView => "Ver",
        Msg::MenuParagraph => "Párrafo",
        Msg::CompactApplicationMenu => "Menú de la aplicación",
        Msg::CompactAllMenus => "Todos los menús",
        Msg::PrefPanelCompactInterface => "Interfaz compacta",
        Msg::PrefPanelInterfaceZoom => "Zoom de la interfaz",
        Msg::PrefPanelCompactTranslucency => "Interfaz translúcida",
        Msg::CompactShowSidebar => "Mostrar barra lateral",
        Msg::CompactHideSidebar => "Ocultar barra lateral",
        Msg::MenuFormat => "Formato",
        Msg::MenuExport => "Exportar",
        Msg::MenuRepository => "Copia y sincronización",
        Msg::MenuHelp => "Ayuda",
        Msg::ItemNew => "Nuevo",
        Msg::ItemOpen => "Abrir",
        Msg::ItemOpenFolder => "Abrir carpeta",
        Msg::ItemOpenRecent => "Abrir recientes",
        Msg::ItemOpenRecentEmpty => "(No hay archivos recientes)",
        Msg::ItemClearRecentFiles => "Borrar archivos recientes",
        Msg::ItemSave => "Guardar",
        Msg::ItemSaveAs => "Guardar como",
        Msg::ItemSaveToPath => "Guardar en una ruta nueva…",
        Msg::MacSavePathHint => {
            "Escribe la ruta completa con el nombre del archivo. Puedes empezar por ~/. Los archivos existentes se conservan."
        }
        Msg::MacSavePathInvalid => "Revisa el nombre del archivo y elige una carpeta existente.",
        Msg::ItemGitSyncSetup => "Activar copia y sincronización",
        Msg::ItemGitSyncNow => "Sincronizar ahora",
        Msg::ItemGitResolveConflict => "Elegir versiones de las notas",
        Msg::ItemNewTab => "Nueva pestaña",
        Msg::ItemOpenInNewTab => "Abrir en nueva pestaña",
        Msg::ItemCloseTab => "Cerrar pestaña",
        Msg::ItemNextTab => "Pestaña siguiente",
        Msg::ItemPrevTab => "Pestaña anterior",
        Msg::ItemExit => "Salir",
        Msg::ItemUndo => "Deshacer",
        Msg::ItemRedo => "Rehacer",
        Msg::ItemCopy => "Copiar",
        Msg::ItemCut => "Cortar",
        Msg::ItemPaste => "Pegar",
        Msg::ItemPastePlain => "Pegar como texto sin formato",
        Msg::ItemSelectAll => "Seleccionar todo",
        Msg::ItemPreviewCopyPlain => "Copiar como texto sin formato",
        Msg::ItemPreviewCopyMarkdown => "Copiar como Markdown",
        Msg::ItemPreviewCopyHtml => "Copiar como HTML",
        Msg::ItemPreviewSelectAll => "Seleccionar todo",
        Msg::ItemPreviewCopyLinkAddress => "Copiar dirección del enlace",
        Msg::ItemCopyCode => "Copiar",
        Msg::ItemTabClose => "Cerrar pestaña",
        Msg::ItemTabCloseOthers => "Cerrar las otras pestañas",
        Msg::ItemTabCloseToTheRight => "Cerrar las pestañas a la derecha",
        Msg::ItemTabRename => "Renombrar",
        Msg::ItemTabCopyPath => "Copiar la ruta del archivo",
        Msg::ItemTabRevealInFileManager => "Mostrar en el administrador de archivos",
        Msg::ItemToggleView => "Cambiar modo de vista",
        Msg::ItemSourceSplitPreview => "Código fuente/Vista previa dividida",
        Msg::ItemVisualEditMode => "Modo edición visual",
        Msg::ItemReadMode => "Modo lectura",
        Msg::ItemToggleSidebar => "Alternar barra lateral",
        Msg::ItemFiles => "Archivos",
        Msg::ItemOutline => "Esquema",
        Msg::ItemFocusMode => "Modo concentración",
        Msg::ItemTypewriterMode => "Modo máquina de escribir",
        Msg::ItemCodeLineNumbers => "Números de línea de código",
        Msg::ItemFind => "Buscar",
        Msg::ItemReplace => "Reemplazar",
        Msg::ItemFindNext => "Buscar siguiente",
        Msg::ItemFindPrevious => "Buscar anterior",
        Msg::ItemCycleTheme => "Cambiar tema",
        Msg::ItemLanguage => "Idioma",
        Msg::ItemBold => "Negrita",
        Msg::ItemItalic => "Cursiva",
        Msg::ItemInlineCode => "Código en línea",
        Msg::ItemStrikethrough => "Tachado",
        Msg::ItemUnderline => "Subrayado",
        Msg::ItemInlineMath => "Fórmula en línea",
        Msg::ItemSuperscript => "Superíndice",
        Msg::ItemSubscript => "Subíndice",
        Msg::ItemClearFormatting => "Borrar formato",
        Msg::ShowOutlinePane => "Mostrar esquema",
        Msg::HideOutlinePane => "Ocultar esquema",
        Msg::ContextTableRow => "Fila",
        Msg::ContextTableColumn => "Columna",
        Msg::ItemLink => "Enlace",
        Msg::ItemImage => "Imagen",
        Msg::ItemParagraph => "Párrafo",
        Msg::ItemH1 => "T1",
        Msg::ItemH2 => "T2",
        Msg::ItemH3 => "T3",
        Msg::ItemH4 => "T4",
        Msg::ItemH5 => "T5",
        Msg::ItemH6 => "T6",
        Msg::ItemBullets => "Viñetas",
        Msg::ItemNumbers => "Numeración",
        Msg::ItemTask => "Tarea",
        Msg::ItemQuote => "Cita",
        Msg::ItemCodeFence => "Bloque de código",
        Msg::ItemFormatTable => "Formatear tabla",
        Msg::ItemAddTableRow => "Agregar fila",
        Msg::ItemDeleteTableRow => "Eliminar fila",
        Msg::ItemMoveRowUp => "Mover fila arriba",
        Msg::ItemMoveRowDown => "Mover fila abajo",
        Msg::ItemAddTableColumn => "Agregar columna",
        Msg::ItemDeleteTableColumn => "Eliminar columna",
        Msg::ItemExportMarkdown => "Exportar Markdown",
        Msg::ItemExportHtml => "Exportar HTML",
        Msg::ItemExportPlainHtml => "Exportar HTML simple",
        Msg::ItemExportPdf => "Exportar PDF",
        Msg::ItemExportLatex => "Exportar LaTeX",
        Msg::ItemExportDocx => "Exportar DOCX",
        Msg::ItemExportPng => "Exportar PNG",
        Msg::ItemExportJpeg => "Exportar JPEG",
        Msg::ItemPublishWechat => "Publicar y exportar (MarkNice)",
        Msg::ItemOrganizeLocalImages => "Organizar imágenes locales…",
        Msg::ItemPreferences => "Preferencias",
        Msg::ItemResetPreferences => "Restablecer preferencias",
        Msg::ItemKeyboardShortcuts => "Atajos de teclado",
        Msg::ItemAboutMarkion => "Acerca de Markion",
        Msg::ItemCheckForUpdates => "Buscar actualizaciones…",
        Msg::ItemMarkdownReference => "Referencia de Markdown",
        Msg::ItemReportIssue => "Informar de un problema",
        Msg::ItemOnlineDocs => "Documentación en línea",
        Msg::EmptyDraftPrompt => "Empieza a escribir…",
        Msg::ItemExamplesTemplates => "Ejemplos y plantillas",
        Msg::ExamplesGalleryGuides => "Guías",
        Msg::ExamplesGalleryTemplates => "Plantillas",
        Msg::ExamplesGalleryClose => "Cerrar",
        Msg::StatusExamplesMissing => {
            "Faltan los ejemplos incluidos. Reinstala Markion para restaurar assets/examples."
        }
        Msg::LabelEditor => "Editor",
        Msg::LabelPreview => "Vista previa",
        Msg::LabelFiles => "Archivos",
        Msg::LabelOutline => "Esquema",
        Msg::LabelTable => "Tabla",
        Msg::LabelYaml => "YAML",
        Msg::VisualTableDeleteTable => "-Tab",
        Msg::LabelImageAlt => "Texto alternativo",
        Msg::LabelImageDestination => "Destino",
        Msg::LabelImageTitle => "Título",
        Msg::CodeLanguage => "lenguaje",
        Msg::CodePlainText => "Texto sin formato",
        Msg::CodeLanguageHint => "Buscar o escribir lenguaje",
        Msg::CodeUseLanguage => "Usar «{0}»",
        Msg::SearchFind => "Buscar",
        Msg::SearchReplace => "Reemplazar",
        Msg::SearchPrev => "Ant.",
        Msg::SearchNext => "Sig.",
        Msg::SearchAll => "Todo",
        Msg::SearchLiteral => "Texto",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "Cerrar",
        Msg::SearchMoveGrip => "Arrastrar para mover · doble clic para restablecer",
        Msg::SearchMatchCase => "Distinguir mayúsculas",
        Msg::SearchUseRegex => "Expresión regular",
        Msg::SearchReplaceCurrent => "Reemplazar",
        Msg::SearchReplaceAll => "Reemplazar todo",
        Msg::SearchUpdating => "Actualizando resultados…",
        Msg::SearchInvalidRegex => "Expresión regular no válida: {0}",
        Msg::SearchReadReplaceUnavailable => {
            "El modo Lectura busca el texto visible; reemplazar no está disponible."
        }
        Msg::StatusCaseSensitiveFind => "Búsqueda sensible a mayúsculas",
        Msg::StatusCaseInsensitiveFind => "Búsqueda sin distinguir mayúsculas",
        Msg::StatusReady => "Listo",
        Msg::StatusContextBranch => "Rama {0}",
        Msg::DialogOrganizeImagesTitle => "¿Copiar las imágenes locales en la carpeta de recursos?",
        Msg::DialogOrganizeImagesDetail => {
            "Se copiarán {0} imagen(es) local(es) fuera del alcance de la vista previa en la carpeta de recursos del documento y se reescribirán sus enlaces."
        }
        Msg::DialogButtonOrganize => "Organizar",
        Msg::StatusOrganizeCompleted => {
            "Se organizaron {0} imagen(es) local(es); el documento no está guardado."
        }
        Msg::StatusOrganizePartial => {
            "Se organizaron {0} imagen(es) local(es); {1} no se pudieron copiar."
        }
        Msg::StatusContextCharacters => "Caracteres {0}",
        Msg::StatusContextWords => "Palabras {0}",
        Msg::StatusContextLineColumn => "Lín. {0}, Col. {1}",
        Msg::StatusRecoveryAvailable => "Recuperación disponible",
        Msg::StatusRecoveredDocument => "Documento no guardado recuperado",
        Msg::StatusRecoveryDiscarded => "Recuperación descartada",
        Msg::StatusWaitingFileTreeConfirm => "Esperando confirmación del árbol de archivos...",
        Msg::StatusOpenCanceled => "Apertura cancelada",
        Msg::StatusOpenFolderCanceled => "Apertura de carpeta cancelada",
        Msg::StatusJumpedToHeading => "Saltar al encabezado",
        Msg::StatusNewDocument => "Nuevo documento",
        Msg::StatusOpening => "Abriendo...",
        Msg::StatusImageLoading => "Cargando imagen…",
        Msg::StatusImageActionUnavailable => "Esta acción no está disponible para imágenes",
        Msg::StatusUnsupportedFile => "Tipo de archivo no compatible: {0}",
        Msg::StatusImageUnavailable => "Imagen no disponible: {0} ({1})",
        Msg::StatusOpeningFolder => "Abriendo carpeta...",
        Msg::StatusChoosingSaveLocation => "Elige dónde guardar. Pulsa Esc para cancelar.",
        Msg::MacSaveLocationHint => "⇧⌘G para ir a una carpeta · Esc para cancelar",
        Msg::StatusEditMode => "Modo código fuente",
        Msg::StatusVisualEditMode => "Modo edición visual",
        Msg::StatusSplitPreviewMode => "Modo vista previa dividida",
        Msg::StatusReadMode => "Modo lectura",
        Msg::StatusSidebarShown => "Barra lateral mostrada",
        Msg::StatusSidebarHidden => "Barra lateral oculta",
        Msg::StatusOutlineShown => "Esquema mostrado",
        Msg::StatusOutlineHidden => "Esquema oculto",
        Msg::StatusFileTreeShown => "Árbol de archivos mostrado",
        Msg::StatusFileTreeHidden => "Árbol de archivos oculto",
        Msg::StatusFilteringFiles => "Filtrando archivos",
        Msg::StatusFileTreeRefreshed => "Árbol de archivos actualizado",
        Msg::StatusFileTreeDuplicated => "Copia creada: {0}",
        Msg::StatusFileTreeDuplicateFailed => "No se pudo crear la copia: {0}",
        Msg::StatusSelectTreeEntryFirst => "Seleccione primero una entrada del árbol de archivos",
        Msg::StatusSaveBeforeRename => "Guarde el documento activo antes de renombrarlo",
        Msg::StatusSaveBeforeMove => "Guarde los documentos sin guardar antes de mover",
        Msg::StatusWaitingDeleteConfirm => "Esperando confirmación de eliminación...",
        Msg::StatusDeleteCanceled => "Eliminación cancelada",
        Msg::StatusAboutMarkion => "Acerca de Markion",
        Msg::StatusMarkdownReference => "Referencia de Markdown",
        Msg::StatusUpdateChecking => "Buscando actualizaciones…",
        Msg::StatusUpdateUpToDate => "Markion está actualizado",
        Msg::StatusUpdateAvailable => "Actualización disponible: {0}",
        Msg::StatusUpdateCheckFailed => "Error al buscar actualizaciones: {0}",
        Msg::StatusUpdateDownloading => "Descargando y verificando Markion {0}…",
        Msg::StatusUpdateInstallFailed => "Error de actualización automática: {0}",
        Msg::StatusUpdateInstalledRestart => {
            "Actualización instalada: reinicia Markion para terminar"
        }
        Msg::StatusKeyboardShortcuts => "Atajos de teclado",
        Msg::StatusUndo => "Deshacer",
        Msg::StatusNothingToUndo => "Nada que deshacer",
        Msg::StatusRedo => "Rehacer",
        Msg::StatusNothingToRedo => "Nada que rehacer",
        Msg::StatusNoFormattingChange => "Sin cambios de formato",
        Msg::StatusNoTableAtCursor => "No hay tabla en el cursor",
        Msg::StatusTableAlreadyFormatted => "Tabla ya formateada",
        Msg::StatusWaitingConfirm => "Esperando confirmación...",
        Msg::StatusCanceled => "Cancelado",
        Msg::StatusExitingMarkion => "Saliendo de Markion",
        Msg::StatusWaitingExitConfirm => "Esperando confirmación para salir...",
        Msg::StatusExitCanceled => "Salida cancelada",
        Msg::StatusWaitingQuitConfirm => "Esperando confirmación para salir...",
        Msg::StatusEditingFindQuery => "Editando consulta de búsqueda",
        Msg::StatusEditingReplacement => "Editando texto de reemplazo",
        Msg::StatusEditing => "Editando",
        Msg::StatusIndentedSelection => "Selección indentada",
        Msg::StatusOutdentedSelection => "Selección desindentada",
        Msg::StatusNothingToIndent => "Nada que indentar",
        Msg::StatusNothingToOutdent => "Nada que desindentar",
        Msg::StatusNoEdit => "Sin edición",
        Msg::StatusClipboardEmpty => "El portapapeles está vacío",
        Msg::StatusCopiedSelection => "Selección copiada",
        Msg::StatusCopiedPreviewPlain => "Selección copiada como texto sin formato",
        Msg::StatusCopiedPreviewMarkdown => "Selección copiada como Markdown",
        Msg::StatusCopiedPreviewHtml => "Selección copiada como HTML",
        Msg::StatusCopiedLinkAddress => "Dirección del enlace copiada",
        Msg::StatusCodeCopied => "Código copiado",
        Msg::StatusPreviewSelectedAll => "Todo el texto de la vista previa seleccionado",
        Msg::StatusNothingToCopy => "Nada seleccionado para copiar",
        Msg::StatusCutSelection => "Selección cortada",
        Msg::StatusNothingToCut => "Nada seleccionado para cortar",
        Msg::StatusComposing => "Componiendo",
        Msg::StatusSelectedTreeEntry => "Entrada del árbol de archivos seleccionada",
        Msg::StatusNoMatchSelected => "Ninguna coincidencia seleccionada",
        Msg::StatusReplacedCurrent => "Coincidencia actual reemplazada",
        Msg::StatusNoMatchesToReplace => "No hay coincidencias para reemplazar",
        Msg::StatusFindQueryEmpty => "La consulta de búsqueda está vacía",
        Msg::StatusNoMatches => "Sin coincidencias",
        Msg::StatusFmtBold => "Negrita",
        Msg::StatusFmtItalic => "Cursiva",
        Msg::StatusFmtInlineCode => "Código en línea",
        Msg::StatusFmtLink => "Insertar enlace",
        Msg::StatusFmtImage => "Insertar imagen",
        Msg::StatusFmtParagraph => "Párrafo",
        Msg::StatusFmtHeading => "Encabezado {0}",
        Msg::StatusFmtBulletedList => "Lista con viñetas",
        Msg::StatusFmtNumberedList => "Lista numerada",
        Msg::StatusFmtTaskList => "Lista de tareas",
        Msg::StatusFmtBlockQuote => "Bloque de cita",
        Msg::StatusFmtCodeBlock => "Bloque de código",
        Msg::StatusFmtFormatTable => "Formatear tabla",
        Msg::StatusFmtAddRow => "Agregar fila de tabla",
        Msg::StatusFmtDeleteRow => "Eliminar fila de tabla",
        Msg::StatusFmtMoveRowUp => "Mover fila arriba",
        Msg::StatusFmtMoveRowDown => "Mover fila abajo",
        Msg::StatusFmtAddColumn => "Agregar columna de tabla",
        Msg::StatusFmtDeleteColumn => "Eliminar columna de tabla",
        Msg::StatusFocusModeOn => "Modo concentración activado",
        Msg::StatusFocusModeOff => "Modo concentración desactivado",
        Msg::StatusTypewriterModeOn => "Modo máquina de escribir activado",
        Msg::StatusTypewriterModeOff => "Modo máquina de escribir desactivado",
        Msg::StatusCodeLineNumbersOn => "Números de línea activados",
        Msg::StatusCodeLineNumbersOff => "Números de línea desactivados",
        Msg::StatusRegexFind => "Búsqueda regex",
        Msg::StatusLiteralFind => "Búsqueda literal",
        Msg::StatusPreferences => "Preferencias",
        Msg::StatusWaitingPreferenceResetConfirm => "Esperando confirmación para restablecer...",
        Msg::StatusPreferencesReset => "Preferencias restablecidas",
        Msg::StatusPreviewAdaptiveWidthOn => "Ancho adaptativo de vista previa activado",
        Msg::StatusPreviewAdaptiveWidthOff => "Ancho adaptativo de vista previa desactivado",
        Msg::StatusSyncScrollOn => "Desplazamiento sincronizado activado",
        Msg::StatusSyncScrollOff => "Desplazamiento sincronizado desactivado",
        Msg::StatusShowHiddenFilesOn => "Mostrar archivos ocultos activado",
        Msg::StatusShowHiddenFilesOff => "Mostrar archivos ocultos desactivado",
        Msg::StatusShowCodeFilesOn => "Mostrar archivos de código activado",
        Msg::StatusShowCodeFilesOff => "Mostrar archivos de código desactivado",
        Msg::StatusStableVisualInlineOn => "La sintaxis en línea permanece oculta",
        Msg::StatusStableVisualInlineOff => "La sintaxis en línea se muestra al editar",
        Msg::StatusOpenInCurrentTabOn => "Abrir en la pestaña actual activado",
        Msg::StatusOpenInCurrentTabOff => "Abrir en la pestaña actual desactivado",
        Msg::StatusMarkdownAutoPairOn => "Autopareado Markdown activado",
        Msg::StatusMarkdownAutoPairOff => "Autopareado Markdown desactivado",
        Msg::StatusSilentSaveOn => "Autoguardar en archivo activado",
        Msg::StatusSilentSaveOff => "Autoguardar en archivo desactivado (solo recuperación)",
        Msg::StatusAutoSaveDelay => "Retraso de autoguardado: {0}s",
        Msg::StatusEditorFontSize => "Tamaño de fuente del código: {0}",
        Msg::StatusRenderedFontSize => "Tamaño de lectura: {0}",
        Msg::StatusParagraphSpacing => "Espacio entre párrafos: {0}",
        Msg::StatusCodeThemeLight => "Tema de código: claro",
        Msg::StatusCodeThemeDark => "Tema de código: oscuro",
        Msg::StatusCodeWrapOn => "Ajuste de líneas de código activado",
        Msg::StatusCodeWrapOff => "Ajuste de líneas de código desactivado",
        Msg::StatusCodeFontSize => "Tamaño de fuente del código: {0}",
        Msg::StatusCodeFontSizeFollowReading => {
            "El tamaño del código ahora sigue el tamaño de lectura"
        }
        Msg::StatusPreferenceResetCanceled => "Restablecimiento de preferencias cancelado",
        Msg::StatusLanguageSet => "Idioma establecido",
        Msg::StatusRecentFilesCleared => "Archivos recientes borrados",
        Msg::StatusRecoveryFailed => "Error de recuperación: {0}",
        Msg::StatusOpened => "{0} abierto",
        Msg::StatusOpenFailed => "Error al abrir: {0}",
        Msg::StatusOpenedFolder => "Carpeta abierta: {0}",
        Msg::StatusWorkspaceFolderMissing => "Carpeta no disponible: {0}",
        Msg::StatusOpenFolderFailed => "Error al abrir la carpeta: {0}",
        Msg::StatusAutoSaved => "{0} guardado automáticamente",
        Msg::StatusRecoverySaved => "{0} guardado para recuperación",
        Msg::StatusAutoSaveFailed => "Error de guardado automático: {0}",
        Msg::StatusFindFailed => "Error de búsqueda: {0}",
        Msg::StatusPreferencesSaveFailed => "Error al guardar preferencias: {0}",
        Msg::StatusSampleThemeSaveFailed => "Error al guardar tema de ejemplo: {0}",
        Msg::StatusSaved => "{0} guardado",
        Msg::StatusSaveFailed => "Error al guardar: {0}",
        Msg::StatusGitSyncRunning => "Sincronizando notas…",
        Msg::StatusGitSyncComplete => "Copia y sincronización completadas",
        Msg::StatusGitSyncFailed => "La copia y sincronización requieren atención: {0}",
        Msg::StatusGitSyncNotConfigured => {
            "La copia y sincronización están desactivadas para este espacio"
        }
        Msg::StatusGitSyncConfigured => "Copia y sincronización listas para {0}",
        Msg::StatusGitIncoming => "Hay {0} actualizaciones entrantes listas",
        Msg::StatusGitAuthenticationPaused => {
            "Las comprobaciones en segundo plano están pausadas hasta volver a conectar"
        }
        Msg::StatusGitWorkspaceUpdating => {
            "No se guardó. Vuelve a intentarlo tras sincronizar o elige otra carpeta."
        }
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\nRama: {1}\nCambios Git actuales: {2}\n\nSe incluirán los archivos seguidos, los nuevos archivos Markdown y de texto, y las imágenes compatibles. Los archivos ocultos, enlaces simbólicos, repositorios anidados y otros binarios requieren revisión."
        }
        Msg::DialogGitConflictDetail => {
            "Elige qué versión conservar para {0}. Podrás terminar la fusión después de resolver todos los conflictos."
        }
        Msg::StatusSaveCanceled => "Guardado cancelado",
        Msg::StatusExportCanceled => "Exportación cancelada",
        Msg::StatusChoosingExportLocation => "Eligiendo ubicación de exportación .{0}...",
        Msg::StatusFetchingExportImages => "Descargando imágenes remotas para la exportación…",
        Msg::StatusExported => "{0} exportado",
        Msg::StatusExportedEngine => "{0} exportado (motor pandoc)",
        Msg::StatusExportedBuiltin => "{0} exportado (conversor integrado)",
        Msg::StatusExportedBuiltinPandocMissing => {
            "{0} exportado (conversor integrado — pandoc no encontrado; instale pandoc para una salida más rica)"
        }
        Msg::StatusExportedBuiltinConversionFailed => {
            "{0} exportado (conversor integrado — falló la conversión con pandoc)"
        }
        Msg::StatusExportFailed => "Error de exportación: {0}",
        Msg::StatusPublishingOpening => "Abriendo el espacio local de publicación de WeChat…",
        Msg::StatusOrganizeRequiresSave => {
            "Guarda el documento antes de organizar imágenes locales."
        }
        Msg::StatusOrganizeNothingToDo => "No hay imágenes locales que organizar.",
        Msg::StatusOrganizeWaitingConfirm => {
            "Esperando confirmación para organizar imágenes locales…"
        }
        Msg::StatusOrganizeCanceled => "Se canceló la organización de imágenes locales.",
        Msg::StatusPublishingOpened => "Espacio local de publicación de WeChat abierto",
        Msg::StatusPublishSetupFailed => "Error al preparar el espacio de publicación: {0}",
        Msg::StatusPublishLaunchFailed => "No se pudo abrir el navegador predeterminado: {0}",
        Msg::StatusCreated => "{0} creado",
        Msg::StatusCreateFileFailed => "Error al crear archivo: {0}",
        Msg::StatusCreateFolderFailed => "Error al crear carpeta: {0}",
        Msg::StatusRenamedTo => "Renombrado a {0}",
        Msg::StatusRenameFailed => "Error al renombrar: {0}",
        Msg::StatusDeleted => "{0} eliminado",
        Msg::StatusDeleteFailed => "Error al eliminar: {0}",
        Msg::StatusShownInFileManager => "Mostrado en el administrador de archivos: {0}",
        Msg::StatusCopiedPath => "Ruta copiada: {0}",
        Msg::StatusCopiedRelativePath => "Ruta relativa copiada: {0}",
        Msg::StatusCopyPathFailed => "No se pudo copiar la ruta: {0}",
        Msg::StatusMovedTo => "Movido a {0}",
        Msg::StatusMoveFailed => "No se pudo mover: {0}",
        Msg::StatusMoveNameCollision => "Ya existe una entrada llamada {0} en el destino",
        Msg::StatusMoveInvalid => "Ese destino no puede recibir esta entrada",
        Msg::StatusShowInFileManagerFailed => {
            "Error al mostrar en el administrador de archivos: {0}"
        }
        Msg::StatusTheme => "Tema: {0}",
        Msg::StatusSystemLightTheme => "Tema claro: {0}",
        Msg::StatusSystemDarkTheme => "Tema oscuro: {0}",
        Msg::StatusMatches => "{0} coincidencias",
        Msg::StatusReplaceFailed => "Error de reemplazo: {0}",
        Msg::StatusReplacedMatches => "{0} coincidencias reemplazadas",
        Msg::StatusMatchPosition => "Coincidencia {0} de {1} en {2}:{3}",
        Msg::StatusFilesVisible => "{0} archivos visibles",
        Msg::StatusFileMatches => "{0} coincidencias de archivos",
        Msg::DialogButtonOk => "Aceptar",
        Msg::DialogButtonCancel => "Cancelar",
        Msg::DialogButtonEnableGitSync => "Activar copia y sincronización",
        Msg::DialogButtonThisComputer => "Versión de este equipo",
        Msg::DialogButtonRemoteVersion => "Versión sincronizada",
        Msg::DialogButtonFinishMerge => "Terminar y continuar la sincronización",
        Msg::DialogButtonFinishAndPush => "Terminar y subir",
        Msg::DialogButtonAbortMerge => "Deshacer este intento de sincronización",
        Msg::DialogButtonDiscard => "Descartar",
        Msg::DialogButtonDelete => "Eliminar",
        Msg::DialogButtonReset => "Restablecer",
        Msg::DialogButtonRestore => "Restaurar",
        Msg::DialogButtonSave => "Guardar",
        Msg::DialogButtonDontSave => "No guardar",
        Msg::DialogButtonExitWithoutSaving => "Salir sin guardar",
        Msg::DialogButtonDiscardAndCloseTabs => "Descartar todo y cerrar",
        Msg::DialogButtonKeepOpen => "Mantener abiertas",
        Msg::DialogButtonDownloadAndInstall => "Descargar e instalar",
        Msg::DialogButtonDownloadUpdate => "Descargar actualización",
        Msg::DialogButtonDownloadManually => "Descargar manualmente",
        Msg::DialogButtonLater => "Más tarde",
        Msg::DialogAboutTitle => "Acerca de Markion",
        Msg::DialogMarkdownReferenceTitle => "Referencia de Markdown",
        Msg::DialogMarkdownReferenceTutorial => "Tutorial de Markdown Kenhuang",
        Msg::DialogAboutVersion => "Versión: {0}",
        Msg::DialogAboutDescription => "Un editor Markdown local-first construido con Rust y GPUI.",
        Msg::DialogAboutProjectWebsite => "Sitio web del proyecto",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => {
            "Si Markion te resulta útil, te agradeceríamos un Star en GitHub. ¡Gracias!"
        }
        Msg::DialogAboutStarLink => "Star en GitHub",
        Msg::DialogUpToDateTitle => "Actualizado",
        Msg::DialogUpToDateDetail => "Estás usando la última versión de Markion.",
        Msg::DialogUpdateAvailableTitle => "Actualización disponible",
        Msg::DialogUpdateAvailableDetail => "Markion {0} está disponible.",
        Msg::DialogUpdateCheckFailedTitle => "Error al buscar actualizaciones",
        Msg::DialogUpdateCheckFailedDetail => {
            "No se pudo buscar actualizaciones:

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "Guarda los cambios antes de actualizar",
        Msg::DialogUpdateSaveFirstDetail => {
            "Guarda todos los documentos abiertos y vuelve a buscar actualizaciones."
        }
        Msg::DialogUpdateInstallFailedTitle => "Error de actualización automática",
        Msg::DialogUpdateInstallFailedDetail => {
            "Markion no pudo descargar, verificar o iniciar la actualización:

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "Actualización instalada",
        Msg::DialogUpdateInstalledRestartDetail => {
            "La actualización está instalada. Reinicia Markion para usar la nueva versión."
        }
        Msg::DialogShortcutsTitle => "Atajos de teclado",
        Msg::DialogPreferencesTitle => "Preferencias",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_ES,
        Msg::DialogRestoreTitle => "¿Restaurar documento no guardado?",
        Msg::DialogRestoreDetail => "Markion encontró un archivo de recuperación no guardado:\n{0}",
        Msg::DialogDiscardTitle => "¿Descartar cambios no guardados?",
        Msg::DialogDiscardNewDetail => "Crear un nuevo documento sin guardar los cambios actuales.",
        Msg::DialogDiscardOpenDetail => "Abrir otro documento sin guardar los cambios actuales.",
        Msg::DialogDiscardOpenTreeDetail => "Abrir {0} sin guardar los cambios actuales.",
        Msg::DialogExitTitle => "¿Guardar los cambios antes de salir?",
        Msg::DialogExitDetail => "Hay cambios sin guardar en {0} documento(s).",
        Msg::DialogCloseUnsavedTitle => "¿Guardar los cambios de {0}?",
        Msg::DialogCloseUnsavedDetail => "Los cambios se perderán si no los guardas.",
        Msg::DialogCloseTabsDirtyTitle => "Pestañas sin guardar mantenidas abiertas",
        Msg::DialogCloseTabsDirtyDetail => {
            "Se mantuvieron abiertas {0} pestaña(s) con cambios sin guardar. Guárdelas y ciérrelas una por una, o descarte ahora todos sus cambios."
        }
        Msg::DialogDeleteTitle => "¿Eliminar la entrada seleccionada del árbol de archivos?",
        Msg::DialogDeleteDetail => "Eliminar {0} del disco.",
        Msg::DialogDeleteFolderRecursiveTitle => "¿Eliminar carpeta y todo su contenido?",
        Msg::DialogDeleteFolderRecursiveDetail => {
            "La carpeta {0} y todo su contenido se eliminarán permanentemente."
        }
        Msg::DialogResetTitle => "¿Restablecer preferencias?",
        Msg::DialogResetDetail => {
            "Tema, modo concentración, modo máquina de escribir, números de línea, ancho de vista previa y barra lateral volverán a los valores predeterminados."
        }
        Msg::PromptOpenMarkdown => "Abrir documento o imagen",
        Msg::PromptOpenFolder => "Abrir carpeta",
        Msg::FileTypeMarkdown => "Documento Markdown",
        Msg::FileTypeStyledHtml => "Documento HTML",
        Msg::FileTypePlainHtml => "Documento HTML simple",
        Msg::FileTypePdf => "Documento PDF",
        Msg::FileTypeLatex => "Documento LaTeX",
        Msg::FileTypeDocx => "Documento Word (DOCX)",
        Msg::FileTypePng => "Imagen PNG",
        Msg::FileTypeJpeg => "Imagen JPEG",
        Msg::ItemImportDocx => "Importar Word (.docx)",
        Msg::ItemCancelDocxImport => "Cancelar importación de Word",
        Msg::PromptImportDocx => "Importar documento de Word",
        Msg::ItemImportDocument => "Importar documento (.html / .odt / .epub)…",
        Msg::PromptImportDocument => "Importar documento HTML, ODT o EPUB",
        Msg::FileTypeImportableDocument => "Documentos importables (HTML, ODT, EPUB)",
        Msg::StatusDocImportReading => "Convirtiendo documento…",
        Msg::StatusDocImportFailed => "Error al importar: {0}",
        Msg::StatusDocImportEmpty => "No se encontró texto convertible en el documento",
        Msg::PromptSaveImportedMarkdown => "Guardar Markdown importado",
        Msg::StatusDocxImportReading => "Convirtiendo documento de Word…",
        Msg::StatusDocxImportCanceled => "Importación de Word cancelada",
        Msg::StatusDocxImportFailed => "Error al importar Word: {0}",
        Msg::StatusDocxImportSaving => "Guardando documento importado…",
        Msg::StatusDocxImportSavedOpenFailed => {
            "El archivo importado se guardó en {0}, pero no se pudo abrir: {1}"
        }
        Msg::StatusDocxImportSavedWithRemnants => {
            "Archivo importado guardado en {0}; hay que limpiar archivos temporales: {1}"
        }
        Msg::StatusDocxImportDestinationOpen => "El destino seleccionado ya está abierto: {0}",
        Msg::DocxErrorRead => "No se pudo leer el archivo seleccionado: {0}",
        Msg::DocxErrorSourceTooLarge => "El DOCX supera el límite de origen de 20 MiB",
        Msg::DocxErrorMacroEnabled => "Los documentos de Word con macros no son compatibles",
        Msg::DocxErrorEncrypted => "Los documentos de Word cifrados no son compatibles",
        Msg::DocxErrorLimitExceeded => "El documento supera un límite seguro de importación",
        Msg::DocxErrorDeadline => "La conversión de Word superó el límite de tiempo",
        Msg::DocxErrorEmpty => "No se encontró contenido recuperable",
        Msg::DocxErrorInvalidDocument => {
            "El archivo seleccionado no es un documento DOCX válido y compatible"
        }
        Msg::DialogDocxImportTitle => "Informe de importación de Word",
        Msg::DialogDocxImportSummary => {
            "Se convirtieron {0} párrafos, {1} tablas, {2} imágenes y {3} notas al pie.\nDiagnóstico: {4} avisos, {5} cambios de formato y {6} posibles pérdidas de contenido.\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "Guardar como Markdown",
        Msg::DialogButtonOpenImportedDraft => "Abrir como borrador",
        Msg::DocxImportDraftTooLarge => {
            "Las imágenes incrustadas superan el tamaño máximo del borrador. Guarda como Markdown para conservarlas en una carpeta separada."
        }
        Msg::DialogButtonContinueImport => "Continuar con pérdida de contenido",
        Msg::DiagnosticInfo => "Aviso",
        Msg::DiagnosticFormattingLoss => "Cambio de formato",
        Msg::DiagnosticContentLoss => "Posible pérdida de contenido",
        Msg::DocxDiagLayoutNormalized => "El diseño de página se normalizó para Markdown",
        Msg::DocxDiagHeadingDepthReduced => "Se redujo la profundidad del encabezado",
        Msg::DocxDiagNumberingNormalized => "Se normalizó la numeración de la lista",
        Msg::DocxDiagUnsafeHyperlink => "Se omitió un enlace no seguro",
        Msg::DocxDiagMissingBookmark => "Falta el destino de un marcador",
        Msg::DocxDiagMergedTableHtml => "Una tabla combinada se conservó como HTML",
        Msg::DocxDiagComplexTableSimplified => "Se simplificó una tabla compleja",
        Msg::DocxDiagFloatingImageNormalized => {
            "Una imagen flotante se convirtió en imagen en línea"
        }
        Msg::DocxDiagMissingImage => "Falta una imagen",
        Msg::DocxDiagUnsupportedImage => "Un formato de imagen no es compatible",
        Msg::DocxDiagUnsupportedEquation => "No se pudo representar una ecuación",
        Msg::DocxDiagRevisionsAccepted => "Los cambios se importaron como vista aceptada",
        Msg::DocxDiagAmbiguousRevision => "Un cambio registrado es ambiguo",
        Msg::DocxDiagUnsupportedContent => "Se omitió contenido no compatible",
        Msg::DocxDiagExternalResourceBlocked => "Se bloqueó un recurso externo",
        Msg::DocxDiagFieldResultPreserved => {
            "El resultado de un campo se conservó como texto visible"
        }
        Msg::SummaryFilesUnit => "archivos",
        Msg::SummaryMatchesUnit => "coincid.",
        Msg::FileTreeFilterPlaceholder => "Filtrar archivos",
        Msg::FileTreeFilterActive => "Filtro: {0}",
        Msg::FileTreeWorkspaceFallback => "Espacio de trabajo",
        Msg::FileTreeMoreHidden => "... {0} más (filtrar para reducir)",
        Msg::FileTreeEmptyState => "Abra un archivo Markdown o de texto para verlo aquí.",
        Msg::FileTreeRecentWorkspaces => "Carpetas recientes",
        Msg::FileTreeContextOpen => "Abrir",
        Msg::FileTreeContextOpenInNewTab => "Abrir en nueva pestaña",
        Msg::FileTreeContextCreateFile => "Nuevo archivo",
        Msg::FileTreeContextCreateFolder => "Nueva carpeta",
        Msg::FileTreeContextRename => "Renombrar",
        Msg::FileTreeContextDuplicate => "Crear copia",
        Msg::FileTreeDuplicateMarker => "copia",
        Msg::FileTreeContextDelete => "Eliminar",
        Msg::FileTreeContextShowInFileManager => "Mostrar en el administrador de archivos",
        Msg::FileTreeContextCopyPath => "Copiar ruta",
        Msg::FileTreeContextCopyRelativePath => "Copiar ruta relativa",
        Msg::FileTreeContextRefresh => "Actualizar",
        Msg::FileTreeContextFilterFiles => "Filtrar archivos",
        Msg::FileTreeNamePromptLabel => "Nombre",
        Msg::StatusNamingEntry => "Escriba un nombre y presione Enter (Esc para cancelar)",
        Msg::StatusNameRequired => "El nombre no puede estar vacío",
        Msg::PrefOn => "activado",
        Msg::PrefOff => "desactivado",
        Msg::PrefSidebarHidden => "oculta",
        Msg::CustomThemeLabel => "{0} (personalizado)",
        Msg::PrefPanelTitle => "Preferencias",
        Msg::PrefPanelThemeSection => "Tema",
        Msg::PrefPanelFollowSystemAppearance => "Seguir la apariencia del sistema",
        Msg::PrefPanelSystemLightTheme => "Tema claro",
        Msg::PrefPanelSystemDarkTheme => "Tema oscuro",
        Msg::PrefPanelLanguageSection => "Idioma",
        Msg::PrefPanelOtherSection => "Otro",
        Msg::PrefPanelStartupSection => "Inicio",
        Msg::PrefPanelStartupRestore => "Restaurar la sesión anterior",
        Msg::PrefPanelStartupBlank => "Documento en blanco",
        Msg::PrefPanelStartupFile => "Abrir un archivo específico…",
        Msg::PrefPanelStartupFolder => "Abrir una carpeta específica…",
        Msg::PrefPanelStartupHint => "Los cambios se aplicarán la próxima vez que inicies Markion.",
        Msg::StatusConfiguredStartupUnavailable => {
            "La ruta de inicio no está disponible. Comprueba la selección en Preferencias → General."
        }
        Msg::QuickOpen => "Apertura rápida",
        Msg::QuickCommands => "Comandos",
        Msg::QuickHeadings => "Títulos",
        Msg::QuickNoMatches => "Sin coincidencias",
        Msg::QuickPin => "Fijar el espacio actual",
        Msg::QuickUnpin => "Desfijar espacio",
        Msg::QuickPinned => "Fijado",
        Msg::RememberReading => "Recordar posiciones de lectura",
        Msg::ForgetReading => "Borrar posiciones de lectura",
        Msg::ReturnToPlace => "Volver atrás",
        Msg::LongForm => "Escritura extensa",
        Msg::Measure => "Ancho de línea",
        Msg::OriginalWidth => "Ancho estándar",
        Msg::TryStyle => "Probar",
        Msg::WritingSample => {
            "El primer tren cruza el río al amanecer. 清晨的阳光落在车窗上，城市渐渐醒来。\nNotas de la mañana · 07:30"
        }
        Msg::Immersive => "Escritura inmersiva",
        Msg::ExitImmersive => "Salir del modo inmersivo",
        Msg::FindPreference => "Buscar ajustes",
        Msg::NoPreference => "Sin ajustes coincidentes",
        Msg::PrefPanelTypographySection => "Tipografía del documento",
        Msg::PrefPanelAutoSaveSection => "Autoguardado",
        Msg::PrefPanelGitSection => "Copia y sincronización",
        Msg::PrefPanelGitBackgroundCheck => {
            "Buscar actualizaciones de este espacio en segundo plano"
        }
        Msg::PrefPanelSilentSave => "Autoguardar en archivo",
        Msg::PrefPanelAutoSaveDelay => "Retraso de inactividad",
        Msg::PrefPanelEditorFontSize => "Tamaño de fuente del código",
        Msg::PrefPanelRenderedFontSize => "Tamaño de lectura",
        Msg::PrefPanelParagraphSpacing => "Espacio entre párrafos",
        Msg::PrefPanelEditorFontFamily => "Fuente del editor",
        Msg::PrefPanelRenderedFontFamily => "Fuente de lectura",
        Msg::PrefPanelCodeFontFamily => "Fuente de código",
        Msg::PrefPanelFontFollowTheme => "Seguir el tema ({0})",
        Msg::PrefPanelFontFollowThemeAction => "Seguir el tema",
        Msg::PrefPanelFontChangeAction => "Cambiar…",
        Msg::PrefPanelFontNotInstalled => "Fuente no instalada; se usará una de respaldo",
        Msg::StatusFontFamilyApplied => "{0}: {1}",
        Msg::StatusFontFamilyFollowTheme => "{0} sigue el tema",
        Msg::PrefPanelFocusMode => "Modo concentración",
        Msg::PrefPanelTypewriterMode => "Modo máquina de escribir",
        Msg::PrefPanelCodeLineNumbers => "Números de línea de código",
        Msg::PrefCompactSpacing => "Espaciado compacto",
        Msg::PrefVisualSourceLines => "Líneas de origen en edición visual",
        Msg::PrefReadOutlineFollow => "Seguir desplazamiento en modo lectura",
        Msg::StatusReadingUnits => "Texto {0} · caracteres CJK y palabras, sin bloques de código",
        Msg::StatusSourceCounts => "Texto · {0}",
        Msg::PrefPanelCodeSection => "Bloques de código",
        Msg::PrefPanelCodeTheme => "Tema de resaltado de código",
        Msg::PrefPanelCodeThemeLight => "Claro",
        Msg::PrefPanelCodeThemeDark => "Oscuro",
        Msg::PrefPanelCodeWrap => "Ajustar líneas largas",
        Msg::PrefPanelVisualCodeFolding => "Permitir plegar código en la edición visual",
        Msg::PrefPanelCodeFontSize => "Tamaño de fuente del código",
        Msg::PrefPanelCodeFontFollowReading => "Seguir tamaño de lectura",
        Msg::PrefPanelPreviewAdaptiveWidth => "Ancho adaptativo de vista previa",
        Msg::PrefPanelSidebar => "Barra lateral",
        Msg::PrefPanelOutlinePosition => "Posición del esquema",
        Msg::PrefPanelOutlineLeft => "Izquierda",
        Msg::PrefPanelOutlineRight => "Derecha",
        Msg::PrefPanelSyncScroll => "Desplazamiento sincronizado",
        Msg::PrefPanelShowHiddenFiles => "Mostrar archivos ocultos",
        Msg::PrefPanelShowCodeFiles => "Mostrar archivos de código",
        Msg::EditorPlaceholderSource => "Empieza a escribir...",
        Msg::PrefPanelStableVisualInline => "Ocultar la sintaxis en línea",
        Msg::VisualInlineEditLink => "Editar enlace",
        Msg::VisualInlineEditFormula => "Editar fórmula",
        Msg::VisualInlineFormulaLabel => "Fórmula",
        Msg::VisualInlineEditSource => "Editar el código",
        Msg::VisualInlineSourceLabel => "Código",
        Msg::PrefPanelOpenInCurrentTab => "Abrir documentos en la pestaña actual",
        Msg::PrefPanelSingleInstance => "Usar una sola instancia",
        Msg::PrefPanelMarkdownAutoPair => "Autopareado Markdown",
        Msg::PrefPanelSlashCommands => "Mostrar comandos rápidos al escribir /",
        Msg::PrefPanelSelectionToolbar => "Mostrar la barra de formato al seleccionar texto",
        Msg::PrefPanelPunctuationAdjacentBold => "Negrita con puntuación sin espacio",
        Msg::PrefPanelHeadingMenu => "Menú de encabezados",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "Cerrar",
        Msg::PrefPanelTabGeneral => "General",
        Msg::PrefPanelTabAppearance => "Apariencia",
        Msg::PrefPanelTabShortcuts => "Atajos",
        Msg::PrefPanelTabExport => "Exportar",
        Msg::PrefExportEngineSection => "Motor de exportación",
        Msg::PrefExportBackendBuiltin => "Escritor integrado (predeterminado)",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "Comprobando la disponibilidad de pandoc…",
        Msg::PrefExportPandocFound => "pandoc encontrado en este sistema",
        Msg::PrefExportPandocMissing => {
            "pandoc no encontrado — las exportaciones recurren al escritor integrado"
        }
        Msg::PrefExportPandocSection => "Opciones de Pandoc",
        Msg::PrefExportPandocPath => "Ruta del programa pandoc",
        Msg::PrefExportPandocPathAuto => "Automático (PATH del sistema)",
        Msg::PrefExportReferenceDoc => "Plantilla de referencia de Word",
        Msg::PrefExportReferenceDocBundled => "Plantilla incluida",
        Msg::PrefExportBrowseAction => "Examinar…",
        Msg::PrefExportResetAction => "Restablecer",
        Msg::PrefExportPdfEngine => "Motor PDF",
        Msg::PrefExportDocxSection => "Word (DOCX)",
        Msg::PrefExportDocxPageSize => "Tamaño de página",
        Msg::PrefExportDocxToc => "Tabla de contenidos (pandoc)",
        Msg::PrefExportDocxImages => "Imágenes",
        Msg::PrefExportDocxImagesEmbed => "Incrustar imágenes",
        Msg::PrefExportDocxImagesText => "Exportar imágenes como texto",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "Tamaño de página",
        Msg::PrefExportPdfMargin => "Margen de página (mm)",
        Msg::PrefExportPdfToc => "Tabla de contenidos",
        Msg::PrefExportPdfPageNumbers => "Números de página",
        Msg::PrefExportPickPandocTitle => "Elegir el programa pandoc",
        Msg::PrefExportPickReferenceTitle => "Elegir una plantilla de referencia de Word",
        Msg::PrefExportPickReferenceFilter => "Documento de Word",
        Msg::StatusExportBackendBuiltin => "La exportación PDF/Word usa el escritor integrado",
        Msg::StatusExportBackendPandoc => "La exportación PDF/Word usa pandoc",
        Msg::StatusExportPandocPathReset => "Ruta de pandoc restablecida al PATH del sistema",
        Msg::StatusExportPandocPathSet => "Ruta del programa pandoc establecida en {0}",
        Msg::StatusExportReferenceDocSet => "Plantilla de referencia de Word establecida en {0}",
        Msg::StatusExportReferenceDocReset => {
            "Plantilla de referencia de Word restablecida a la incluida"
        }
        Msg::ShortcutCapturePrompt => "Pulsa las teclas… (Esc cancela)",
        Msg::ShortcutErrorNotAssignable => {
            "Esa tecla no se puede asignar. Añade un modificador o usa F1–F12."
        }
        Msg::ShortcutErrorConflict => "Ya lo usa {0}",
        Msg::ShortcutResetAction => "Restablecer",
        Msg::StatusShortcutUpdated => "Atajo establecido en {0}",
        Msg::StatusShortcutReset => "Atajo restablecido al valor predeterminado",
        Msg::DiagramLoading => "Renderizando diagrama…",
        Msg::DiagramZoomHint => "Haz clic para ampliar",
        Msg::DiagramUnsupported => "Este formato de diagrama no es compatible.",
        Msg::DiagramInputTooLarge => "El código del diagrama supera el límite de tamaño.",
        Msg::DiagramInvalidSource => "El código del diagrama no es válido.",
        Msg::DiagramUnsafeOutput => "La salida del diagrama se bloqueó por seguridad.",
        Msg::DiagramRenderFailed => "No se pudo renderizar el diagrama.",
        Msg::MathRendering => "Renderizando fórmula…",
        Msg::MathInvalid => "La fórmula no es válida.",
        Msg::MathTooLarge => "La fórmula supera el límite de tamaño de renderizado.",
        Msg::MathUnsupported => "La fórmula usa notación o glifos no compatibles.",
        Msg::MathRenderFailed => "No se pudo renderizar la fórmula.",
        Msg::EditSource => "Editar fuente",
        Msg::TitleModified => "Modificado",
        Msg::TitleSaved => "Guardado",
        Msg::StatusSavedLocally => "Guardado localmente",
        Msg::TooltipMinimizeWindow => "Minimizar",
        Msg::TooltipMaximizeWindow => "Maximizar",
        Msg::TooltipRestoreWindow => "Restaurar",
        Msg::TooltipCloseWindow => "Cerrar",
    }
}

const PREFERENCES_DETAIL_ES: &str = "Tema: {0}\nModo concentración: {1}\nModo máquina de escribir: {2}\nNúmeros de línea: {3}\nAncho adaptativo: {4}\nBarra lateral: {5}\nTamaño de fuente del código: {6}\nTamaño de lectura: {7}\nEspacio entre párrafos: {8}\nAutoguardar en archivo: {12}\nRetraso de autoguardado: {13}s\n\nPreferencias: {9}\nTemas personalizados: {10}\nTemas instalados: {11}\nInterlineado: {14}%";

// ---------------------------------------------------------------------------
// Chinese (Simplified)
// ---------------------------------------------------------------------------

fn zh(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "应用更新",
        Msg::PrefPanelAutomaticUpdateDownloads => "自动下载更新",
        Msg::PrefPanelUpdateCheckHint => "每 5 小时检查一次，下载完成后由你确认重启更新。",
        Msg::PrefPanelManualUpdateHint => {
            "每 5 小时检查一次。当前安装方式需通过浏览器手动下载更新。"
        }
        Msg::StatusUpdateReady => "Markion {0} 已就绪，重启即可更新",
        Msg::StatusUpdateInstalling => "正在安装更新…",
        Msg::DialogUpdateReadyTitle => "更新已就绪",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} 已下载并通过校验。现在重启安装，或继续工作，稍后再更新。"
        }
        Msg::DialogButtonRestartAndUpdate => "重启并更新",

        Msg::PrefPanelLineSpacing => "行间距（100% 为默认）",
        Msg::StatusLineSpacing => "行间距：{0}",
        Msg::MenuFile => "文件",
        Msg::MenuEdit => "编辑",
        Msg::MenuView => "视图",
        Msg::MenuParagraph => "段落",
        Msg::CompactApplicationMenu => "应用菜单",
        Msg::CompactAllMenus => "所有菜单",
        Msg::PrefPanelCompactInterface => "简洁界面",
        Msg::PrefPanelInterfaceZoom => "界面缩放",
        Msg::PrefPanelCompactTranslucency => "界面半透明",
        Msg::CompactShowSidebar => "显示侧边栏",
        Msg::CompactHideSidebar => "收起侧边栏",
        Msg::MenuFormat => "格式",
        Msg::MenuExport => "导出",
        Msg::MenuRepository => "备份与同步",
        Msg::MenuHelp => "帮助",

        Msg::ItemNew => "新建",
        Msg::ItemOpen => "打开",
        Msg::ItemOpenFolder => "打开文件夹",
        Msg::ItemOpenRecent => "打开最近文件",
        Msg::ItemOpenRecentEmpty => "（暂无最近文件）",
        Msg::ItemClearRecentFiles => "清除最近文件",
        Msg::ItemSave => "保存",
        Msg::ItemSaveAs => "另存为",
        Msg::ItemSaveToPath => "按路径另存为…",
        Msg::MacSavePathHint => {
            "输入包含文件名的完整路径，可用 ~/ 表示个人目录。只创建新文件，不覆盖已有文件。"
        }
        Msg::MacSavePathInvalid => "请检查文件名，并指定已存在的文件夹。",
        Msg::ItemGitSyncSetup => "开启备份与同步",
        Msg::ItemGitSyncNow => "立即同步",
        Msg::ItemGitResolveConflict => "选择笔记版本",
        Msg::ItemNewTab => "新建标签页",
        Msg::ItemOpenInNewTab => "在新标签页打开",
        Msg::ItemCloseTab => "关闭标签页",
        Msg::ItemNextTab => "下一个标签页",
        Msg::ItemPrevTab => "上一个标签页",
        Msg::ItemExit => "退出",

        Msg::ItemUndo => "撤销",
        Msg::ItemRedo => "重做",
        Msg::ItemCopy => "复制",
        Msg::ItemCut => "剪切",
        Msg::ItemPaste => "粘贴",
        Msg::ItemPastePlain => "粘贴为纯文本",
        Msg::ItemSelectAll => "全选",
        Msg::ItemPreviewCopyPlain => "复制为纯文本",
        Msg::ItemPreviewCopyMarkdown => "复制为 Markdown",
        Msg::ItemPreviewCopyHtml => "复制为 HTML",
        Msg::ItemPreviewSelectAll => "全选",
        Msg::ItemPreviewCopyLinkAddress => "复制链接地址",
        Msg::ItemCopyCode => "复制",
        Msg::ItemTabClose => "关闭标签页",
        Msg::ItemTabCloseOthers => "关闭其他标签页",
        Msg::ItemTabCloseToTheRight => "关闭右侧标签页",
        Msg::ItemTabRename => "重命名",
        Msg::ItemTabCopyPath => "复制文件路径",
        Msg::ItemTabRevealInFileManager => "在文件管理器中显示",

        Msg::ItemToggleView => "循环切换视图模式",
        Msg::ItemSourceSplitPreview => "源码/分栏预览",
        Msg::ItemVisualEditMode => "可视化编辑模式",
        Msg::ItemReadMode => "阅读模式",
        Msg::ItemToggleSidebar => "切换侧边栏",
        Msg::ItemFiles => "文件",
        Msg::ItemOutline => "大纲",
        Msg::ItemFocusMode => "专注模式",
        Msg::ItemTypewriterMode => "打字机模式",
        Msg::ItemCodeLineNumbers => "代码行号",
        Msg::ItemFind => "查找",
        Msg::ItemReplace => "替换",
        Msg::ItemFindNext => "查找下一个",
        Msg::ItemFindPrevious => "查找上一个",
        Msg::ItemCycleTheme => "切换主题",
        Msg::ItemLanguage => "语言",

        Msg::ItemBold => "加粗",
        Msg::ItemItalic => "斜体",
        Msg::ItemInlineCode => "行内代码",
        Msg::ItemStrikethrough => "删除线",
        Msg::ItemUnderline => "下划线",
        Msg::ItemInlineMath => "行内公式",
        Msg::ItemSuperscript => "上标",
        Msg::ItemSubscript => "下标",
        Msg::ItemClearFormatting => "清除格式",
        Msg::ShowOutlinePane => "显示大纲",
        Msg::HideOutlinePane => "收起大纲",
        Msg::ContextTableRow => "行",
        Msg::ContextTableColumn => "列",
        Msg::ItemLink => "链接",
        Msg::ItemImage => "图片",
        Msg::ItemParagraph => "段落",
        Msg::ItemH1 => "一级标题",
        Msg::ItemH2 => "二级标题",
        Msg::ItemH3 => "三级标题",
        Msg::ItemH4 => "四级标题",
        Msg::ItemH5 => "五级标题",
        Msg::ItemH6 => "六级标题",
        Msg::ItemBullets => "无序列表",
        Msg::ItemNumbers => "有序列表",
        Msg::ItemTask => "任务列表",
        Msg::ItemQuote => "引用",
        Msg::ItemCodeFence => "代码块",
        Msg::ItemFormatTable => "格式化表格",
        Msg::ItemAddTableRow => "添加表格行",
        Msg::ItemDeleteTableRow => "删除表格行",
        Msg::ItemMoveRowUp => "上移表格行",
        Msg::ItemMoveRowDown => "下移表格行",
        Msg::ItemAddTableColumn => "添加表格列",
        Msg::ItemDeleteTableColumn => "删除表格列",

        Msg::ItemExportMarkdown => "导出 Markdown",
        Msg::ItemExportHtml => "导出 HTML",
        Msg::ItemExportPlainHtml => "导出纯 HTML",
        Msg::ItemExportPdf => "导出 PDF",
        Msg::ItemExportLatex => "导出 LaTeX",
        Msg::ItemExportDocx => "导出 DOCX",
        Msg::ItemExportPng => "导出 PNG",
        Msg::ItemExportJpeg => "导出 JPEG",
        Msg::ItemPublishWechat => "发布与导出（MarkNice）",
        Msg::ItemOrganizeLocalImages => "整理本地图片…",

        Msg::ItemPreferences => "首选项",
        Msg::ItemResetPreferences => "重置首选项",
        Msg::ItemKeyboardShortcuts => "键盘快捷键",
        Msg::ItemAboutMarkion => "关于 Markion",
        Msg::ItemCheckForUpdates => "检查更新…",
        Msg::ItemMarkdownReference => "Markdown 参考",
        Msg::ItemReportIssue => "反馈问题",
        Msg::ItemOnlineDocs => "在线文档",
        Msg::EmptyDraftPrompt => "开始写作…",
        Msg::ItemExamplesTemplates => "样例与模板",
        Msg::ExamplesGalleryGuides => "样例指南",
        Msg::ExamplesGalleryTemplates => "写作模板",
        Msg::ExamplesGalleryClose => "关闭",
        Msg::StatusExamplesMissing => "未找到内置样例，请重新安装 Markion 以恢复 assets/examples。",

        Msg::LabelEditor => "编辑器",
        Msg::LabelPreview => "预览",
        Msg::LabelFiles => "文件",
        Msg::LabelOutline => "大纲",
        Msg::LabelTable => "表格",
        Msg::LabelYaml => "YAML 头",
        Msg::VisualTableDeleteTable => "删表",
        Msg::LabelImageAlt => "替代文本",
        Msg::LabelImageDestination => "目标",
        Msg::LabelImageTitle => "标题",
        Msg::CodeLanguage => "语言",
        Msg::CodePlainText => "纯文本",
        Msg::CodeLanguageHint => "搜索或输入语言",
        Msg::CodeUseLanguage => "使用“{0}”",

        Msg::SearchFind => "查找",
        Msg::SearchReplace => "替换",
        Msg::SearchPrev => "上一个",
        Msg::SearchNext => "下一个",
        Msg::SearchAll => "全部",
        Msg::SearchLiteral => "文本",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "关闭",
        Msg::SearchMoveGrip => "拖动以移动 · 双击复位",
        Msg::SearchMatchCase => "区分大小写",
        Msg::SearchUseRegex => "正则表达式",
        Msg::SearchReplaceCurrent => "替换",
        Msg::SearchReplaceAll => "全部替换",
        Msg::SearchUpdating => "正在更新结果…",
        Msg::SearchInvalidRegex => "无效的正则表达式：{0}",
        Msg::SearchReadReplaceUnavailable => "阅读模式搜索渲染后的可见文本，不支持替换。",
        Msg::StatusCaseSensitiveFind => "区分大小写查找",
        Msg::StatusCaseInsensitiveFind => "不区分大小写查找",

        Msg::StatusReady => "就绪",
        Msg::StatusContextBranch => "分支 {0}",
        Msg::DialogOrganizeImagesTitle => "将本地图片复制到资源文件夹？",
        Msg::DialogOrganizeImagesDetail => {
            "预览范围外的 {0} 张本地图片将被复制到文档的资源文件夹，并重写对应链接。"
        }
        Msg::DialogButtonOrganize => "整理",
        Msg::StatusOrganizeCompleted => "已整理 {0} 张本地图片；文档尚未保存。",
        Msg::StatusOrganizePartial => "已整理 {0} 张本地图片；{1} 张复制失败。",
        Msg::StatusContextCharacters => "字符 {0}",
        Msg::StatusContextWords => "词数 {0}",
        Msg::StatusContextLineColumn => "行 {0}，列 {1}",
        Msg::StatusRecoveryAvailable => "有可恢复的文档",
        Msg::StatusRecoveredDocument => "已恢复未保存的文档",
        Msg::StatusRecoveryDiscarded => "已放弃恢复",
        Msg::StatusWaitingFileTreeConfirm => "等待文件树确认…",
        Msg::StatusOpenCanceled => "已取消打开",
        Msg::StatusOpenFolderCanceled => "已取消打开文件夹",
        Msg::StatusJumpedToHeading => "已跳转到标题",
        Msg::StatusNewDocument => "新文档",
        Msg::StatusOpening => "正在打开…",
        Msg::StatusImageLoading => "正在加载图片…",
        Msg::StatusImageActionUnavailable => "图片标签页不支持此操作",
        Msg::StatusUnsupportedFile => "不支持的文件类型：{0}",
        Msg::StatusImageUnavailable => "图片不可用：{0}（{1}）",
        Msg::StatusOpeningFolder => "正在打开文件夹…",
        Msg::StatusChoosingSaveLocation => "请选择保存位置，按 Esc 取消。",
        Msg::MacSaveLocationHint => "⇧⌘G 前往文件夹 · Esc 取消",
        Msg::StatusEditMode => "源码模式",
        Msg::StatusVisualEditMode => "可视化编辑模式",
        Msg::StatusSplitPreviewMode => "分栏预览模式",
        Msg::StatusReadMode => "阅读模式",
        Msg::StatusSidebarShown => "已显示侧边栏",
        Msg::StatusSidebarHidden => "已隐藏侧边栏",
        Msg::StatusOutlineShown => "已显示大纲",
        Msg::StatusOutlineHidden => "已隐藏大纲",
        Msg::StatusFileTreeShown => "已显示文件树",
        Msg::StatusFileTreeHidden => "已隐藏文件树",
        Msg::StatusFilteringFiles => "正在筛选文件",
        Msg::StatusFileTreeRefreshed => "已刷新文件树",
        Msg::StatusFileTreeDuplicated => "已创建副本 {0}",
        Msg::StatusFileTreeDuplicateFailed => "创建副本失败：{0}",
        Msg::StatusSelectTreeEntryFirst => "请先选择一个文件树条目",
        Msg::StatusSaveBeforeRename => "重命名前请先保存当前文档",
        Msg::StatusSaveBeforeMove => "移动前请先保存被移动文件中的未保存更改",
        Msg::StatusWaitingDeleteConfirm => "等待删除确认…",
        Msg::StatusDeleteCanceled => "已取消删除",
        Msg::StatusAboutMarkion => "关于 Markion",
        Msg::StatusMarkdownReference => "Markdown 参考",
        Msg::StatusUpdateChecking => "正在检查更新…",
        Msg::StatusUpdateUpToDate => "Markion 已是最新版本",
        Msg::StatusUpdateAvailable => "发现新版本：{0}",
        Msg::StatusUpdateCheckFailed => "检查更新失败：{0}",
        Msg::StatusUpdateDownloading => "正在下载并验证 Markion {0}…",
        Msg::StatusUpdateInstallFailed => "自动更新失败：{0}",
        Msg::StatusUpdateInstalledRestart => "更新已安装，重启 Markion 即可完成",
        Msg::StatusKeyboardShortcuts => "键盘快捷键",
        Msg::StatusUndo => "已撤销",
        Msg::StatusNothingToUndo => "没有可撤销的操作",
        Msg::StatusRedo => "已重做",
        Msg::StatusNothingToRedo => "没有可重做的操作",
        Msg::StatusNoFormattingChange => "格式无变化",
        Msg::StatusNoTableAtCursor => "光标处没有表格",
        Msg::StatusTableAlreadyFormatted => "表格已是格式化的",
        Msg::StatusWaitingConfirm => "等待确认…",
        Msg::StatusCanceled => "已取消",
        Msg::StatusExitingMarkion => "正在退出 Markion",
        Msg::StatusWaitingExitConfirm => "等待退出确认…",
        Msg::StatusExitCanceled => "已取消退出",
        Msg::StatusWaitingQuitConfirm => "等待退出确认…",
        Msg::StatusEditingFindQuery => "正在编辑查找内容",
        Msg::StatusEditingReplacement => "正在编辑替换内容",
        Msg::StatusEditing => "编辑中",
        Msg::StatusIndentedSelection => "已增加缩进",
        Msg::StatusOutdentedSelection => "已减少缩进",
        Msg::StatusNothingToIndent => "没有可缩进的内容",
        Msg::StatusNothingToOutdent => "没有可减少缩进的内容",
        Msg::StatusNoEdit => "无编辑",
        Msg::StatusClipboardEmpty => "剪贴板为空",
        Msg::StatusCopiedSelection => "已复制所选内容",
        Msg::StatusCopiedPreviewPlain => "已复制为纯文本",
        Msg::StatusCopiedPreviewMarkdown => "已复制为 Markdown",
        Msg::StatusCopiedPreviewHtml => "已复制为 HTML",
        Msg::StatusCopiedLinkAddress => "已复制链接地址",
        Msg::StatusCodeCopied => "已复制代码",
        Msg::StatusPreviewSelectedAll => "已选中全部预览文本",
        Msg::StatusNothingToCopy => "没有可复制的内容",
        Msg::StatusCutSelection => "已剪切所选内容",
        Msg::StatusNothingToCut => "没有可剪切的内容",
        Msg::StatusComposing => "输入中",
        Msg::StatusSelectedTreeEntry => "已选择文件树条目",
        Msg::StatusNoMatchSelected => "未选中匹配项",
        Msg::StatusReplacedCurrent => "已替换当前匹配",
        Msg::StatusNoMatchesToReplace => "没有可替换的匹配",
        Msg::StatusFindQueryEmpty => "查找内容为空",
        Msg::StatusNoMatches => "未找到匹配",

        Msg::StatusFmtBold => "加粗",
        Msg::StatusFmtItalic => "斜体",
        Msg::StatusFmtInlineCode => "行内代码",
        Msg::StatusFmtLink => "插入链接",
        Msg::StatusFmtImage => "插入图片",
        Msg::StatusFmtParagraph => "段落",
        Msg::StatusFmtHeading => "{0} 级标题",
        Msg::StatusFmtBulletedList => "无序列表",
        Msg::StatusFmtNumberedList => "有序列表",
        Msg::StatusFmtTaskList => "任务列表",
        Msg::StatusFmtBlockQuote => "引用",
        Msg::StatusFmtCodeBlock => "代码块",
        Msg::StatusFmtFormatTable => "格式化表格",
        Msg::StatusFmtAddRow => "添加表格行",
        Msg::StatusFmtDeleteRow => "删除表格行",
        Msg::StatusFmtMoveRowUp => "上移表格行",
        Msg::StatusFmtMoveRowDown => "下移表格行",
        Msg::StatusFmtAddColumn => "添加表格列",
        Msg::StatusFmtDeleteColumn => "删除表格列",
        Msg::StatusFocusModeOn => "专注模式已开启",
        Msg::StatusFocusModeOff => "专注模式已关闭",
        Msg::StatusTypewriterModeOn => "打字机模式已开启",
        Msg::StatusTypewriterModeOff => "打字机模式已关闭",
        Msg::StatusCodeLineNumbersOn => "代码行号已开启",
        Msg::StatusCodeLineNumbersOff => "代码行号已关闭",
        Msg::StatusRegexFind => "正则查找",
        Msg::StatusLiteralFind => "字面查找",
        Msg::StatusPreferences => "首选项",
        Msg::StatusWaitingPreferenceResetConfirm => "等待重置首选项确认…",
        Msg::StatusPreferencesReset => "首选项已重置",
        Msg::StatusPreviewAdaptiveWidthOn => "预览自适应宽度已开启",
        Msg::StatusPreviewAdaptiveWidthOff => "预览自适应宽度已关闭",
        Msg::StatusSyncScrollOn => "同步滚动已开启",
        Msg::StatusSyncScrollOff => "同步滚动已关闭",
        Msg::StatusShowHiddenFilesOn => "显示隐藏文件已开启",
        Msg::StatusShowHiddenFilesOff => "显示隐藏文件已关闭",
        Msg::StatusShowCodeFilesOn => "显示代码文件已开启",
        Msg::StatusShowCodeFilesOff => "显示代码文件已关闭",
        Msg::StatusStableVisualInlineOn => "行内语法保持隐藏",
        Msg::StatusStableVisualInlineOff => "编辑时显示行内语法",
        Msg::StatusOpenInCurrentTabOn => "在当前标签页打开已开启",
        Msg::StatusOpenInCurrentTabOff => "在当前标签页打开已关闭",
        Msg::StatusMarkdownAutoPairOn => "Markdown 自动配对已开启",
        Msg::StatusMarkdownAutoPairOff => "Markdown 自动配对已关闭",
        Msg::StatusSilentSaveOn => "已开启自动保存到原文件",
        Msg::StatusSilentSaveOff => "已关闭自动保存到原文件（仅保留恢复快照）",
        Msg::StatusAutoSaveDelay => "自动保存间隔：{0} 秒",
        Msg::StatusEditorFontSize => "源码字号：{0}",
        Msg::StatusRenderedFontSize => "阅读字号：{0}",
        Msg::StatusParagraphSpacing => "段落间距：{0}",
        Msg::StatusCodeThemeLight => "代码高亮主题：浅色",
        Msg::StatusCodeThemeDark => "代码高亮主题：深色",
        Msg::StatusCodeWrapOn => "代码自动换行已开启",
        Msg::StatusCodeWrapOff => "代码自动换行已关闭",
        Msg::StatusCodeFontSize => "代码字号：{0}",
        Msg::StatusCodeFontSizeFollowReading => "代码字号已跟随阅读字号",
        Msg::StatusPreferenceResetCanceled => "已取消重置首选项",
        Msg::StatusLanguageSet => "已设置语言",
        Msg::StatusRecentFilesCleared => "已清除最近文件",

        Msg::StatusRecoveryFailed => "恢复失败：{0}",
        Msg::StatusOpened => "已打开 {0}",
        Msg::StatusOpenFailed => "打开失败：{0}",
        Msg::StatusOpenedFolder => "已打开文件夹 {0}",
        Msg::StatusWorkspaceFolderMissing => "文件夹已不可用：{0}",
        Msg::StatusOpenFolderFailed => "打开文件夹失败：{0}",
        Msg::StatusAutoSaved => "已自动保存 {0}",
        Msg::StatusRecoverySaved => "已保存恢复副本 {0}",
        Msg::StatusAutoSaveFailed => "自动保存失败：{0}",
        Msg::StatusFindFailed => "查找失败：{0}",
        Msg::StatusPreferencesSaveFailed => "首选项保存失败：{0}",
        Msg::StatusSampleThemeSaveFailed => "示例主题保存失败：{0}",
        Msg::StatusSaved => "已保存 {0}",
        Msg::StatusSaveFailed => "保存失败：{0}",
        Msg::StatusGitSyncRunning => "正在同步笔记…",
        Msg::StatusGitSyncComplete => "备份与同步已完成",
        Msg::StatusGitSyncFailed => "备份与同步需要处理：{0}",
        Msg::StatusGitSyncNotConfigured => "当前工作区尚未开启备份与同步",
        Msg::StatusGitSyncConfigured => "已为 {0} 开启备份与同步",
        Msg::StatusGitIncoming => "有 {0} 项传入更新可同步",
        Msg::StatusGitAuthenticationPaused => "后台检查已暂停，请重新连接",
        Msg::StatusGitWorkspaceUpdating => "未保存。请在同步结束后重试，或另存到其他文件夹。",
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\n分支：{1}\n当前 Git 更改：{2}\n\nMarkion 将包含已跟踪文件，以及新的 Markdown、文本和受支持图片。隐藏文件、符号链接、嵌套仓库和其他二进制文件需要检查。"
        }
        Msg::DialogGitConflictDetail => "请选择要为 {0} 保留的版本。解决全部冲突后即可完成合并。",
        Msg::StatusSaveCanceled => "已取消保存",
        Msg::StatusExportCanceled => "已取消导出",
        Msg::StatusChoosingExportLocation => "正在选择 .{0} 导出位置…",
        Msg::StatusFetchingExportImages => "正在获取导出所需的网络图片…",
        Msg::StatusExported => "已导出 {0}",
        Msg::StatusExportedEngine => "已导出 {0}（pandoc 引擎）",
        Msg::StatusExportedBuiltin => "已导出 {0}（内置导出）",
        Msg::StatusExportedBuiltinPandocMissing => {
            "已导出 {0}（内置简易导出——未找到 pandoc；安装 pandoc 可获得更高质量）"
        }
        Msg::StatusExportedBuiltinConversionFailed => "已导出 {0}（内置简易导出——pandoc 转换失败）",
        Msg::StatusExportFailed => "导出失败：{0}",
        Msg::StatusPublishingOpening => "正在打开本地微信公众号发布工作区…",
        Msg::StatusOrganizeRequiresSave => "请先保存文档，再整理本地图片。",
        Msg::StatusOrganizeNothingToDo => "没有需要整理的本地图片。",
        Msg::StatusOrganizeWaitingConfirm => "等待确认整理本地图片…",
        Msg::StatusOrganizeCanceled => "已取消整理本地图片。",
        Msg::StatusPublishingOpened => "已打开本地微信公众号发布工作区",
        Msg::StatusPublishSetupFailed => "发布工作区初始化失败：{0}",
        Msg::StatusPublishLaunchFailed => "无法打开默认浏览器：{0}",
        Msg::StatusCreated => "已创建 {0}",
        Msg::StatusCreateFileFailed => "创建文件失败：{0}",
        Msg::StatusCreateFolderFailed => "创建文件夹失败：{0}",
        Msg::StatusRenamedTo => "已重命名为 {0}",
        Msg::StatusRenameFailed => "重命名失败：{0}",
        Msg::StatusDeleted => "已删除 {0}",
        Msg::StatusDeleteFailed => "删除失败：{0}",
        Msg::StatusShownInFileManager => "已在系统资源管理器中显示：{0}",
        Msg::StatusCopiedPath => "已复制路径：{0}",
        Msg::StatusCopiedRelativePath => "已复制相对路径：{0}",
        Msg::StatusCopyPathFailed => "无法复制路径：{0}",
        Msg::StatusMovedTo => "已移动到 {0}",
        Msg::StatusMoveFailed => "无法移动：{0}",
        Msg::StatusMoveNameCollision => "目标位置已存在同名项 {0}",
        Msg::StatusMoveInvalid => "无法将此项放到该目标",
        Msg::StatusShowInFileManagerFailed => "在系统资源管理器中显示失败：{0}",
        Msg::StatusTheme => "主题：{0}",
        Msg::StatusSystemLightTheme => "浅色主题：{0}",
        Msg::StatusSystemDarkTheme => "深色主题：{0}",
        Msg::StatusMatches => "找到 {0} 个匹配",
        Msg::StatusReplaceFailed => "替换失败：{0}",
        Msg::StatusReplacedMatches => "已替换 {0} 处匹配",
        Msg::StatusMatchPosition => "第 {0} 个，共 {1} 个匹配（{2}:{3}）",
        Msg::StatusFilesVisible => "可见 {0} 个文件",
        Msg::StatusFileMatches => "{0} 个匹配文件",

        Msg::DialogButtonOk => "确定",
        Msg::DialogButtonCancel => "取消",
        Msg::DialogButtonEnableGitSync => "开启备份与同步",
        Msg::DialogButtonThisComputer => "此电脑的版本",
        Msg::DialogButtonRemoteVersion => "已同步的版本",
        Msg::DialogButtonFinishMerge => "完成并继续同步",
        Msg::DialogButtonFinishAndPush => "完成并上传",
        Msg::DialogButtonAbortMerge => "撤销本次同步尝试",
        Msg::DialogButtonDiscard => "放弃",
        Msg::DialogButtonDelete => "删除",
        Msg::DialogButtonReset => "重置",
        Msg::DialogButtonRestore => "恢复",
        Msg::DialogButtonSave => "保存",
        Msg::DialogButtonDontSave => "不保存",
        Msg::DialogButtonExitWithoutSaving => "不保存退出",
        Msg::DialogButtonDiscardAndCloseTabs => "全部放弃并关闭",
        Msg::DialogButtonKeepOpen => "保持打开",
        Msg::DialogButtonDownloadAndInstall => "下载并安装",
        Msg::DialogButtonDownloadUpdate => "下载新版本",
        Msg::DialogButtonDownloadManually => "手动下载",
        Msg::DialogButtonLater => "稍后",

        Msg::DialogAboutTitle => "关于 Markion",
        Msg::DialogMarkdownReferenceTitle => "Markdown 参考",
        Msg::DialogMarkdownReferenceTutorial => "垦荒学园 Markdown 教程",
        Msg::DialogAboutVersion => "版本：{0}",
        Msg::DialogAboutDescription => "一款使用 Rust 与 GPUI 构建的本地优先 Markdown 编辑器。",
        Msg::DialogAboutProjectWebsite => "项目网站",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => "觉得有用的话，欢迎给个 Star，谢谢！",
        Msg::DialogAboutStarLink => "在 GitHub 上 Star",
        Msg::DialogUpToDateTitle => "已是最新版本",
        Msg::DialogUpToDateDetail => "您正在使用最新版本的 Markion。",
        Msg::DialogUpdateAvailableTitle => "发现新版本",
        Msg::DialogUpdateAvailableDetail => "Markion {0} 已发布。",
        Msg::DialogUpdateCheckFailedTitle => "检查更新失败",
        Msg::DialogUpdateCheckFailedDetail => {
            "无法检查更新：

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "请先保存更改",
        Msg::DialogUpdateSaveFirstDetail => "请保存所有打开的文档，然后重新检查更新。",
        Msg::DialogUpdateInstallFailedTitle => "自动更新失败",
        Msg::DialogUpdateInstallFailedDetail => {
            "Markion 无法下载、验证或启动更新：

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "更新已安装",
        Msg::DialogUpdateInstalledRestartDetail => "新版本已安装。重启 Markion 即可使用新版本。",
        Msg::DialogShortcutsTitle => "键盘快捷键",
        Msg::DialogPreferencesTitle => "首选项",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_ZH,
        Msg::DialogRestoreTitle => "恢复未保存的文档？",
        Msg::DialogRestoreDetail => "Markion 发现了一个未保存的恢复文件：\n{0}",
        Msg::DialogDiscardTitle => "放弃未保存的更改？",
        Msg::DialogDiscardNewDetail => "新建文档而不保存当前更改。",
        Msg::DialogDiscardOpenDetail => "打开其他文档而不保存当前更改。",
        Msg::DialogDiscardOpenTreeDetail => "打开 {0} 而不保存当前更改。",
        Msg::DialogExitTitle => "退出前保存更改？",
        Msg::DialogExitDetail => "有 {0} 个文档含未保存的更改。",
        Msg::DialogCloseUnsavedTitle => "是否保存对 {0} 的更改？",
        Msg::DialogCloseUnsavedDetail => "如果不保存，这些更改将会丢失。",
        Msg::DialogCloseTabsDirtyTitle => "已保留未保存的标签页",
        Msg::DialogCloseTabsDirtyDetail => {
            "已保留 {0} 个含未保存修改的标签页。可逐个保存后关闭，也可现在放弃全部修改并关闭。"
        }
        Msg::DialogDeleteTitle => "删除选中的文件树条目？",
        Msg::DialogDeleteDetail => "从磁盘删除 {0}。",
        Msg::DialogDeleteFolderRecursiveTitle => "删除文件夹及其所有内容？",
        Msg::DialogDeleteFolderRecursiveDetail => "文件夹 {0} 及其中的所有内容将被永久删除。",
        Msg::DialogResetTitle => "重置首选项？",
        Msg::DialogResetDetail => {
            "主题、专注模式、打字机模式、代码行号、预览宽度以及侧边栏设置将恢复为默认值。"
        }
        Msg::PromptOpenMarkdown => "打开文档或图片",
        Msg::PromptOpenFolder => "打开文件夹",
        Msg::FileTypeMarkdown => "Markdown 文档",
        Msg::FileTypeStyledHtml => "HTML 文档",
        Msg::FileTypePlainHtml => "纯 HTML 文档",
        Msg::FileTypePdf => "PDF 文档",
        Msg::FileTypeLatex => "LaTeX 文档",
        Msg::FileTypeDocx => "Word 文档（DOCX）",
        Msg::FileTypePng => "PNG 图像",
        Msg::FileTypeJpeg => "JPEG 图像",
        Msg::ItemImportDocx => "导入 Word（.docx）",
        Msg::ItemCancelDocxImport => "取消 Word 导入",
        Msg::PromptImportDocx => "导入 Word 文档",
        Msg::ItemImportDocument => "导入文档（.html / .odt / .epub）…",
        Msg::PromptImportDocument => "导入 HTML、ODT 或 EPUB 文档",
        Msg::FileTypeImportableDocument => "可导入文档（HTML、ODT、EPUB）",
        Msg::StatusDocImportReading => "正在转换文档…",
        Msg::StatusDocImportFailed => "文档导入失败：{0}",
        Msg::StatusDocImportEmpty => "文档中未找到可转换的文本内容",
        Msg::PromptSaveImportedMarkdown => "保存导入的 Markdown",
        Msg::StatusDocxImportReading => "正在转换 Word 文档…",
        Msg::StatusDocxImportCanceled => "已取消 Word 导入",
        Msg::StatusDocxImportFailed => "Word 导入失败：{0}",
        Msg::StatusDocxImportSaving => "正在保存导入的文档…",
        Msg::StatusDocxImportSavedOpenFailed => "导入结果已保存到 {0}，但无法打开：{1}",
        Msg::StatusDocxImportSavedWithRemnants => "导入结果已保存到 {0}；以下临时文件需要清理：{1}",
        Msg::StatusDocxImportDestinationOpen => "所选目标已在标签页中打开：{0}",
        Msg::DocxErrorRead => "无法读取所选文件：{0}",
        Msg::DocxErrorSourceTooLarge => "DOCX 超过 20 MiB 源文件限制",
        Msg::DocxErrorMacroEnabled => "不支持启用宏的 Word 文档",
        Msg::DocxErrorEncrypted => "不支持加密的 Word 文档",
        Msg::DocxErrorLimitExceeded => "文档超过安全导入限制",
        Msg::DocxErrorDeadline => "Word 转换超过时间限制",
        Msg::DocxErrorEmpty => "未找到可恢复的文档内容",
        Msg::DocxErrorInvalidDocument => "所选文件不是有效且受支持的 DOCX 文档",
        Msg::DialogDocxImportTitle => "Word 导入报告",
        Msg::DialogDocxImportSummary => {
            "已转换 {0} 个段落、{1} 个表格、{2} 张图片和 {3} 条脚注。\n诊断：{4} 条提示、{5} 处格式变化、{6} 处可能的内容丢失。\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "另存为 Markdown",
        Msg::DialogButtonOpenImportedDraft => "打开为未保存文档",
        Msg::DocxImportDraftTooLarge => {
            "内嵌图片超出未保存文档的大小限制。另存为 Markdown 可将图片保存在单独的文件夹中。"
        }
        Msg::DialogButtonContinueImport => "确认内容丢失并继续",
        Msg::DiagnosticInfo => "提示",
        Msg::DiagnosticFormattingLoss => "格式变化",
        Msg::DiagnosticContentLoss => "可能的内容丢失",
        Msg::DocxDiagLayoutNormalized => "页面布局已按 Markdown 规范化",
        Msg::DocxDiagHeadingDepthReduced => "标题层级已降低",
        Msg::DocxDiagNumberingNormalized => "列表编号已规范化",
        Msg::DocxDiagUnsafeHyperlink => "已省略不安全的链接",
        Msg::DocxDiagMissingBookmark => "书签目标不存在",
        Msg::DocxDiagMergedTableHtml => "合并单元格表格已保留为 HTML",
        Msg::DocxDiagComplexTableSimplified => "复杂表格已简化",
        Msg::DocxDiagFloatingImageNormalized => "浮动图片已转换为行内图片",
        Msg::DocxDiagMissingImage => "图片缺失",
        Msg::DocxDiagUnsupportedImage => "不支持该图片格式",
        Msg::DocxDiagUnsupportedEquation => "无法表示该公式",
        Msg::DocxDiagRevisionsAccepted => "修订已按接受后的视图导入",
        Msg::DocxDiagAmbiguousRevision => "修订内容存在歧义",
        Msg::DocxDiagUnsupportedContent => "已省略不支持的文档内容",
        Msg::DocxDiagExternalResourceBlocked => "已阻止外部资源",
        Msg::DocxDiagFieldResultPreserved => "域结果已保留为可见文本",

        Msg::SummaryFilesUnit => "个文件",
        Msg::SummaryMatchesUnit => "个匹配",

        Msg::FileTreeFilterPlaceholder => "筛选文件",
        Msg::FileTreeFilterActive => "筛选：{0}",
        Msg::FileTreeWorkspaceFallback => "工作区",
        Msg::FileTreeMoreHidden => "……还有 {0} 项（筛选以缩小范围）",
        Msg::FileTreeEmptyState => "打开一个 Markdown 或文本文件即可在此处查看。",
        Msg::FileTreeRecentWorkspaces => "最近的文件夹",
        Msg::FileTreeContextOpen => "打开",
        Msg::FileTreeContextOpenInNewTab => "在新标签页中打开",
        Msg::FileTreeContextCreateFile => "新建文件",
        Msg::FileTreeContextCreateFolder => "新建文件夹",
        Msg::FileTreeContextRename => "重命名",
        Msg::FileTreeContextDuplicate => "创建副本",
        Msg::FileTreeDuplicateMarker => "副本",
        Msg::FileTreeContextDelete => "删除",
        Msg::FileTreeContextShowInFileManager => "在系统资源管理器中显示",
        Msg::FileTreeContextCopyPath => "复制路径",
        Msg::FileTreeContextCopyRelativePath => "复制相对路径",
        Msg::FileTreeContextRefresh => "刷新",
        Msg::FileTreeContextFilterFiles => "筛选文件",
        Msg::FileTreeNamePromptLabel => "名称",
        Msg::StatusNamingEntry => "输入名称后按回车确认（Esc 取消）",
        Msg::StatusNameRequired => "名称不能为空",

        Msg::PrefOn => "开",
        Msg::PrefOff => "关",
        Msg::PrefSidebarHidden => "隐藏",
        Msg::CustomThemeLabel => "{0}（自定义）",

        Msg::PrefPanelTitle => "首选项",
        Msg::PrefPanelThemeSection => "主题",
        Msg::PrefPanelFollowSystemAppearance => "跟随系统外观",
        Msg::PrefPanelSystemLightTheme => "浅色主题",
        Msg::PrefPanelSystemDarkTheme => "深色主题",
        Msg::PrefPanelLanguageSection => "语言",
        Msg::PrefPanelOtherSection => "其他",
        Msg::PrefPanelStartupSection => "启动",
        Msg::PrefPanelStartupRestore => "恢复上次会话",
        Msg::PrefPanelStartupBlank => "新建空白文档",
        Msg::PrefPanelStartupFile => "打开指定文件…",
        Msg::PrefPanelStartupFolder => "打开指定文件夹…",
        Msg::PrefPanelStartupHint => "更改将在下次启动 Markion 时生效。",
        Msg::StatusConfiguredStartupUnavailable => {
            "启动路径不可用。请在「偏好设置 → 通用」中检查选择。"
        }
        Msg::QuickOpen => "快速打开",
        Msg::QuickCommands => "命令",
        Msg::QuickHeadings => "标题",
        Msg::QuickNoMatches => "没有匹配项",
        Msg::QuickPin => "收藏当前工作区",
        Msg::QuickUnpin => "取消工作区收藏",
        Msg::QuickPinned => "已收藏",
        Msg::RememberReading => "记住阅读位置",
        Msg::ForgetReading => "清除阅读位置",
        Msg::ReturnToPlace => "返回上一位置",
        Msg::LongForm => "中文长文",
        Msg::Measure => "行宽",
        Msg::OriginalWidth => "标准行宽",
        Msg::TryStyle => "试用预设",
        Msg::WritingSample => {
            "清晨，第一班列车驶过江面。阳光落在车窗上，对岸的街道渐渐热闹起来。The city wakes up.\n晨间笔记 · 07:30"
        }
        Msg::Immersive => "沉浸写作",
        Msg::ExitImmersive => "退出沉浸写作",
        Msg::FindPreference => "搜索偏好设置",
        Msg::NoPreference => "没有匹配的设置",
        Msg::PrefPanelTypographySection => "文档排版",
        Msg::PrefPanelAutoSaveSection => "自动保存",
        Msg::PrefPanelGitSection => "备份与同步",
        Msg::PrefPanelGitBackgroundCheck => "在后台检查当前工作区的更新",
        Msg::PrefPanelSilentSave => "自动保存到原文件",
        Msg::PrefPanelAutoSaveDelay => "空闲间隔",
        Msg::PrefPanelEditorFontSize => "源码字号",
        Msg::PrefPanelRenderedFontSize => "阅读字号",
        Msg::PrefPanelParagraphSpacing => "段落间距",
        Msg::PrefPanelEditorFontFamily => "源码字体",
        Msg::PrefPanelRenderedFontFamily => "阅读字体",
        Msg::PrefPanelCodeFontFamily => "代码字体",
        Msg::PrefPanelFontFollowTheme => "跟随主题({0})",
        Msg::PrefPanelFontFollowThemeAction => "跟随主题",
        Msg::PrefPanelFontChangeAction => "更改…",
        Msg::PrefPanelFontNotInstalled => "本机未安装该字体,将使用回退字体",
        Msg::StatusFontFamilyApplied => "{0}:{1}",
        Msg::StatusFontFamilyFollowTheme => "{0}跟随主题",
        Msg::PrefPanelFocusMode => "专注模式",
        Msg::PrefPanelTypewriterMode => "打字机模式",
        Msg::PrefPanelCodeLineNumbers => "代码行号",
        Msg::PrefCompactSpacing => "紧凑间距",
        Msg::PrefVisualSourceLines => "可视化编辑显示源码行号",
        Msg::PrefReadOutlineFollow => "阅读时大纲跟随滚动",
        Msg::StatusReadingUnits => "正文 {0} 字词（汉字与单词，不含代码块）",
        Msg::StatusSourceCounts => "源文 · {0}",
        Msg::PrefPanelCodeSection => "代码块",
        Msg::PrefPanelCodeTheme => "代码高亮主题",
        Msg::PrefPanelCodeThemeLight => "浅色",
        Msg::PrefPanelCodeThemeDark => "深色",
        Msg::PrefPanelCodeWrap => "长行自动换行",
        Msg::PrefPanelVisualCodeFolding => "允许折叠代码（可视化编辑）",
        Msg::PrefPanelCodeFontSize => "代码字号",
        Msg::PrefPanelCodeFontFollowReading => "跟随阅读字号",
        Msg::PrefPanelPreviewAdaptiveWidth => "预览自适应宽度",
        Msg::PrefPanelSyncScroll => "同步滚动",
        Msg::PrefPanelShowHiddenFiles => "显示隐藏的文件夹/文件",
        Msg::PrefPanelShowCodeFiles => "显示代码文件",
        Msg::EditorPlaceholderSource => "开始输入...",
        Msg::PrefPanelStableVisualInline => "编辑时保持隐藏行内语法",
        Msg::VisualInlineEditLink => "编辑链接",
        Msg::VisualInlineEditFormula => "编辑公式",
        Msg::VisualInlineFormulaLabel => "公式",
        Msg::VisualInlineEditSource => "编辑源码",
        Msg::VisualInlineSourceLabel => "源码",
        Msg::PrefPanelOpenInCurrentTab => "在当前标签页打开文档",
        Msg::PrefPanelSingleInstance => "单实例模式",
        Msg::PrefPanelMarkdownAutoPair => "Markdown 自动配对",
        Msg::PrefPanelSlashCommands => "输入 / 显示快捷命令",
        Msg::PrefPanelSelectionToolbar => "选中文本时显示格式工具栏",
        Msg::PrefPanelPunctuationAdjacentBold => "粗体含标点无需空格",
        Msg::PrefPanelSidebar => "侧边栏",
        Msg::PrefPanelOutlinePosition => "大纲位置",
        Msg::PrefPanelOutlineLeft => "左侧",
        Msg::PrefPanelOutlineRight => "右侧",
        Msg::PrefPanelHeadingMenu => "标题菜单",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "关闭",
        Msg::PrefPanelTabGeneral => "常规",
        Msg::PrefPanelTabAppearance => "外观",
        Msg::PrefPanelTabShortcuts => "快捷键",
        Msg::PrefPanelTabExport => "导出",
        Msg::PrefExportEngineSection => "导出引擎",
        Msg::PrefExportBackendBuiltin => "内置写入器（默认）",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "正在检测 pandoc…",
        Msg::PrefExportPandocFound => "已在此系统上检测到 pandoc",
        Msg::PrefExportPandocMissing => "未找到 pandoc——导出将回退到内置写入器",
        Msg::PrefExportPandocSection => "Pandoc 选项",
        Msg::PrefExportPandocPath => "pandoc 程序路径",
        Msg::PrefExportPandocPathAuto => "自动（系统 PATH）",
        Msg::PrefExportReferenceDoc => "Word 样式参考模板",
        Msg::PrefExportReferenceDocBundled => "内置模板",
        Msg::PrefExportBrowseAction => "浏览…",
        Msg::PrefExportResetAction => "重置",
        Msg::PrefExportPdfEngine => "PDF 引擎",
        Msg::PrefExportDocxSection => "Word（DOCX）",
        Msg::PrefExportDocxPageSize => "页面尺寸",
        Msg::PrefExportDocxToc => "目录（pandoc）",
        Msg::PrefExportDocxImages => "图片",
        Msg::PrefExportDocxImagesEmbed => "嵌入图片",
        Msg::PrefExportDocxImagesText => "图片导出为文本",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "页面尺寸",
        Msg::PrefExportPdfMargin => "页边距（毫米）",
        Msg::PrefExportPdfToc => "目录",
        Msg::PrefExportPdfPageNumbers => "页码",
        Msg::PrefExportPickPandocTitle => "选择 pandoc 程序",
        Msg::PrefExportPickReferenceTitle => "选择 Word 样式参考模板",
        Msg::PrefExportPickReferenceFilter => "Word 文档",
        Msg::StatusExportBackendBuiltin => "PDF/Word 导出将使用内置写入器",
        Msg::StatusExportBackendPandoc => "PDF/Word 导出将使用 pandoc",
        Msg::StatusExportPandocPathReset => "pandoc 路径已重置为系统 PATH",
        Msg::StatusExportPandocPathSet => "pandoc 程序路径已设为 {0}",
        Msg::StatusExportReferenceDocSet => "Word 样式参考模板已设为 {0}",
        Msg::StatusExportReferenceDocReset => "Word 样式参考模板已重置为内置默认",
        Msg::ShortcutCapturePrompt => "请按下按键…（Esc 取消）",
        Msg::ShortcutErrorNotAssignable => "该按键无法分配，请添加修饰键或使用 F1–F12。",
        Msg::ShortcutErrorConflict => "已被“{0}”占用",
        Msg::ShortcutResetAction => "重置",
        Msg::StatusShortcutUpdated => "快捷键已设置为 {0}",
        Msg::StatusShortcutReset => "快捷键已恢复默认",
        Msg::DiagramLoading => "正在渲染图表…",
        Msg::DiagramZoomHint => "点击放大",
        Msg::DiagramUnsupported => "不支持此图表格式。",
        Msg::DiagramInputTooLarge => "图表源代码超过大小限制。",
        Msg::DiagramInvalidSource => "图表源代码无效。",
        Msg::DiagramUnsafeOutput => "出于安全原因，图表输出已被拦截。",
        Msg::DiagramRenderFailed => "图表渲染失败。",
        Msg::MathRendering => "正在渲染公式…",
        Msg::MathInvalid => "公式无效。",
        Msg::MathTooLarge => "公式超过渲染大小限制。",
        Msg::MathUnsupported => "公式包含不支持的记法或字形。",
        Msg::MathRenderFailed => "公式渲染失败。",
        Msg::EditSource => "编辑源码",
        Msg::TitleModified => "已修改",
        Msg::TitleSaved => "已保存",
        Msg::StatusSavedLocally => "已保存到本地",
        Msg::TooltipMinimizeWindow => "最小化",
        Msg::TooltipMaximizeWindow => "最大化",
        Msg::TooltipRestoreWindow => "还原",
        Msg::TooltipCloseWindow => "关闭",
    }
}

const PREFERENCES_DETAIL_ZH: &str = "主题：{0}\n专注模式：{1}\n打字机模式：{2}\n代码行号：{3}\n预览自适应宽度：{4}\n侧边栏：{5}\n源码字号：{6}\n阅读字号：{7}\n段落间距：{8}\n自动保存到原文件：{12}\n自动保存间隔：{13} 秒\n\n首选项：{9}\n主题目录：{10}\n已安装自定义主题：{11}\n行间距: {14}%";

// ---------------------------------------------------------------------------
// Traditional Chinese (Taiwan regional terminology)
// ---------------------------------------------------------------------------

fn zh_hant(msg: Msg) -> &'static str {
    match msg {
        Msg::PrefPanelUpdatesSection => "應用程式更新",
        Msg::PrefPanelAutomaticUpdateDownloads => "自動下載更新",
        Msg::PrefPanelUpdateCheckHint => "每 5 小時檢查一次，下載完成後由你確認重新啟動更新。",
        Msg::PrefPanelManualUpdateHint => {
            "每 5 小時檢查一次。目前的安裝方式需透過瀏覽器手動下載更新。"
        }
        Msg::StatusUpdateReady => "Markion {0} 已就緒，重新啟動即可更新",
        Msg::StatusUpdateInstalling => "正在安裝更新…",
        Msg::DialogUpdateReadyTitle => "更新已就緒",
        Msg::DialogUpdateReadyDetail => {
            "Markion {0} 已下載並通過驗證。現在重新啟動安裝，或繼續工作，稍後再更新。"
        }
        Msg::DialogButtonRestartAndUpdate => "重新啟動並更新",

        Msg::PrefPanelLineSpacing => "行距（100% 為預設）",
        Msg::StatusLineSpacing => "行距：{0}",
        Msg::MenuFile => "檔案",
        Msg::MenuEdit => "編輯",
        Msg::MenuView => "檢視",
        Msg::MenuParagraph => "段落",
        Msg::CompactApplicationMenu => "應用程式選單",
        Msg::CompactAllMenus => "所有選單",
        Msg::PrefPanelCompactInterface => "簡潔介面",
        Msg::PrefPanelInterfaceZoom => "介面縮放",
        Msg::PrefPanelCompactTranslucency => "介面半透明",
        Msg::CompactShowSidebar => "顯示側邊欄",
        Msg::CompactHideSidebar => "收合側邊欄",
        Msg::MenuFormat => "格式",
        Msg::MenuExport => "匯出",
        Msg::MenuRepository => "備份與同步",
        Msg::MenuHelp => "說明",

        Msg::ItemNew => "新增",
        Msg::ItemOpen => "開啟",
        Msg::ItemOpenFolder => "開啟資料夾",
        Msg::ItemOpenRecent => "開啟最近檔案",
        Msg::ItemOpenRecentEmpty => "（暫無最近檔案）",
        Msg::ItemClearRecentFiles => "清除最近檔案",
        Msg::ItemSave => "儲存",
        Msg::ItemSaveAs => "另存新檔",
        Msg::ItemSaveToPath => "依路徑另存新檔…",
        Msg::MacSavePathHint => {
            "輸入包含檔名的完整路徑，可用 ~/ 表示個人目錄。只建立新檔，不覆蓋現有檔案。"
        }
        Msg::MacSavePathInvalid => "請檢查檔名，並指定已存在的資料夾。",
        Msg::ItemGitSyncSetup => "開啟備份與同步",
        Msg::ItemGitSyncNow => "立即同步",
        Msg::ItemGitResolveConflict => "選擇筆記版本",
        Msg::ItemNewTab => "新增分頁",
        Msg::ItemOpenInNewTab => "在新分頁開啟",
        Msg::ItemCloseTab => "關閉分頁",
        Msg::ItemNextTab => "下一個分頁",
        Msg::ItemPrevTab => "上一個分頁",
        Msg::ItemExit => "結束",

        Msg::ItemUndo => "復原",
        Msg::ItemRedo => "取消復原",
        Msg::ItemCopy => "複製",
        Msg::ItemCut => "剪下",
        Msg::ItemPaste => "貼上",
        Msg::ItemPastePlain => "貼上為純文字",
        Msg::ItemSelectAll => "全選",
        Msg::ItemPreviewCopyPlain => "複製為純文字",
        Msg::ItemPreviewCopyMarkdown => "複製為 Markdown",
        Msg::ItemPreviewCopyHtml => "複製為 HTML",
        Msg::ItemPreviewSelectAll => "全選",
        Msg::ItemPreviewCopyLinkAddress => "複製連結地址",
        Msg::ItemCopyCode => "複製",
        Msg::ItemTabClose => "關閉分頁",
        Msg::ItemTabCloseOthers => "關閉其他分頁",
        Msg::ItemTabCloseToTheRight => "關閉右側分頁",
        Msg::ItemTabRename => "重新命名",
        Msg::ItemTabCopyPath => "複製檔案路徑",
        Msg::ItemTabRevealInFileManager => "在檔案管理員中顯示",

        Msg::ItemToggleView => "循環切換檢視模式",
        Msg::ItemSourceSplitPreview => "原始碼/分割預覽",
        Msg::ItemVisualEditMode => "視覺化編輯模式",
        Msg::ItemReadMode => "閱讀模式",
        Msg::ItemToggleSidebar => "切換側邊欄",
        Msg::ItemFiles => "檔案",
        Msg::ItemOutline => "大綱",
        Msg::ItemFocusMode => "專注模式",
        Msg::ItemTypewriterMode => "打字機模式",
        Msg::ItemCodeLineNumbers => "程式碼行號",
        Msg::ItemFind => "尋找",
        Msg::ItemReplace => "取代",
        Msg::ItemFindNext => "尋找下一個",
        Msg::ItemFindPrevious => "尋找上一個",
        Msg::ItemCycleTheme => "切換佈景主題",
        Msg::ItemLanguage => "語言",

        Msg::ItemBold => "粗體",
        Msg::ItemItalic => "斜體",
        Msg::ItemInlineCode => "行內程式碼",
        Msg::ItemStrikethrough => "刪除線",
        Msg::ItemUnderline => "底線",
        Msg::ItemInlineMath => "行內公式",
        Msg::ItemSuperscript => "上標",
        Msg::ItemSubscript => "下標",
        Msg::ItemClearFormatting => "清除格式",
        Msg::ShowOutlinePane => "顯示大綱",
        Msg::HideOutlinePane => "收合大綱",
        Msg::ContextTableRow => "列",
        Msg::ContextTableColumn => "欄",
        Msg::ItemLink => "連結",
        Msg::ItemImage => "圖片",
        Msg::ItemParagraph => "段落",
        Msg::ItemH1 => "一級標題",
        Msg::ItemH2 => "二級標題",
        Msg::ItemH3 => "三級標題",
        Msg::ItemH4 => "四級標題",
        Msg::ItemH5 => "五級標題",
        Msg::ItemH6 => "六級標題",
        Msg::ItemBullets => "無序清單",
        Msg::ItemNumbers => "有序清單",
        Msg::ItemTask => "工作清單",
        Msg::ItemQuote => "引用",
        Msg::ItemCodeFence => "程式碼區塊",
        Msg::ItemFormatTable => "格式化表格",
        Msg::ItemAddTableRow => "新增表格列",
        Msg::ItemDeleteTableRow => "刪除表格列",
        Msg::ItemMoveRowUp => "上移表格列",
        Msg::ItemMoveRowDown => "下移表格列",
        Msg::ItemAddTableColumn => "新增表格欄",
        Msg::ItemDeleteTableColumn => "刪除表格欄",

        Msg::ItemExportMarkdown => "匯出 Markdown",
        Msg::ItemExportHtml => "匯出 HTML",
        Msg::ItemExportPlainHtml => "匯出純 HTML",
        Msg::ItemExportPdf => "匯出 PDF",
        Msg::ItemExportLatex => "匯出 LaTeX",
        Msg::ItemExportDocx => "匯出 DOCX",
        Msg::ItemExportPng => "匯出 PNG",
        Msg::ItemExportJpeg => "匯出 JPEG",
        Msg::ItemPublishWechat => "發佈與匯出（MarkNice）",
        Msg::ItemOrganizeLocalImages => "整理本機圖片…",

        Msg::ItemPreferences => "偏好設定",
        Msg::ItemResetPreferences => "重設偏好設定",
        Msg::ItemKeyboardShortcuts => "鍵盤快速鍵",
        Msg::ItemAboutMarkion => "關於 Markion",
        Msg::ItemCheckForUpdates => "檢查更新…",
        Msg::ItemMarkdownReference => "Markdown 參考",
        Msg::ItemReportIssue => "回報問題",
        Msg::ItemOnlineDocs => "線上文件",
        Msg::EmptyDraftPrompt => "開始寫作…",
        Msg::ItemExamplesTemplates => "範例與範本",
        Msg::ExamplesGalleryGuides => "範例指南",
        Msg::ExamplesGalleryTemplates => "寫作範本",
        Msg::ExamplesGalleryClose => "關閉",
        Msg::StatusExamplesMissing => "找不到內建範例，請重新安裝 Markion 以還原 assets/examples。",

        Msg::LabelEditor => "編輯器",
        Msg::LabelPreview => "預覽",
        Msg::LabelFiles => "檔案",
        Msg::LabelOutline => "大綱",
        Msg::LabelTable => "表格",
        Msg::LabelYaml => "YAML 頭",
        Msg::VisualTableDeleteTable => "刪表",
        Msg::LabelImageAlt => "替代文字",
        Msg::LabelImageDestination => "目標",
        Msg::LabelImageTitle => "標題",
        Msg::CodeLanguage => "語言",
        Msg::CodePlainText => "純文字",
        Msg::CodeLanguageHint => "搜尋或輸入語言",
        Msg::CodeUseLanguage => "使用「{0}」",

        Msg::SearchFind => "尋找",
        Msg::SearchReplace => "取代",
        Msg::SearchPrev => "上一個",
        Msg::SearchNext => "下一個",
        Msg::SearchAll => "全部",
        Msg::SearchLiteral => "文字",
        Msg::SearchRegexMark => ".*",
        Msg::SearchCaseInsensitiveMark => "aa",
        Msg::SearchCaseSensitiveMark => "Aa",
        Msg::SearchProgress => "{0}/{1}",
        Msg::SearchClose => "關閉",
        Msg::SearchMoveGrip => "拖曳以移動 · 按兩下復位",
        Msg::SearchMatchCase => "區分大小寫",
        Msg::SearchUseRegex => "正規表示式",
        Msg::SearchReplaceCurrent => "取代",
        Msg::SearchReplaceAll => "全部取代",
        Msg::SearchUpdating => "正在更新結果…",
        Msg::SearchInvalidRegex => "無效的正規表示式：{0}",
        Msg::SearchReadReplaceUnavailable => "閱讀模式搜尋渲染後的可見文字，不支援取代。",
        Msg::StatusCaseSensitiveFind => "區分大小寫尋找",
        Msg::StatusCaseInsensitiveFind => "不區分大小寫尋找",

        Msg::StatusReady => "就緒",
        Msg::StatusContextBranch => "分支 {0}",
        Msg::DialogOrganizeImagesTitle => "將本機圖片複製到資源資料夾？",
        Msg::DialogOrganizeImagesDetail => {
            "預覽範圍外的 {0} 張本機圖片將被複製到文件的資源資料夾，並改寫對應連結。"
        }
        Msg::DialogButtonOrganize => "整理",
        Msg::StatusOrganizeCompleted => "已整理 {0} 張本機圖片；文件尚未儲存。",
        Msg::StatusOrganizePartial => "已整理 {0} 張本機圖片；{1} 張複製失敗。",
        Msg::StatusContextCharacters => "字元 {0}",
        Msg::StatusContextWords => "詞數 {0}",
        Msg::StatusContextLineColumn => "行 {0}，列 {1}",
        Msg::StatusRecoveryAvailable => "有可復原的文件",
        Msg::StatusRecoveredDocument => "已復原未儲存的文件",
        Msg::StatusRecoveryDiscarded => "已放棄復原",
        Msg::StatusWaitingFileTreeConfirm => "等待檔案樹確認…",
        Msg::StatusOpenCanceled => "已取消開啟",
        Msg::StatusOpenFolderCanceled => "已取消開啟資料夾",
        Msg::StatusJumpedToHeading => "已跳至標題",
        Msg::StatusNewDocument => "新文件",
        Msg::StatusOpening => "正在開啟…",
        Msg::StatusImageLoading => "正在載入圖片…",
        Msg::StatusImageActionUnavailable => "圖片分頁不支援此操作",
        Msg::StatusUnsupportedFile => "不支援的檔案類型：{0}",
        Msg::StatusImageUnavailable => "圖片無法使用：{0}（{1}）",
        Msg::StatusOpeningFolder => "正在開啟資料夾…",
        Msg::StatusChoosingSaveLocation => "請選擇儲存位置，按 Esc 取消。",
        Msg::MacSaveLocationHint => "⇧⌘G 前往檔案夾 · Esc 取消",
        Msg::StatusEditMode => "原始碼模式",
        Msg::StatusVisualEditMode => "視覺化編輯模式",
        Msg::StatusSplitPreviewMode => "分割預覽模式",
        Msg::StatusReadMode => "閱讀模式",
        Msg::StatusSidebarShown => "已顯示側邊欄",
        Msg::StatusSidebarHidden => "已隱藏側邊欄",
        Msg::StatusOutlineShown => "已顯示大綱",
        Msg::StatusOutlineHidden => "已隱藏大綱",
        Msg::StatusFileTreeShown => "已顯示檔案樹",
        Msg::StatusFileTreeHidden => "已隱藏檔案樹",
        Msg::StatusFilteringFiles => "正在篩選檔案",
        Msg::StatusFileTreeRefreshed => "已重新整理檔案樹",
        Msg::StatusFileTreeDuplicated => "已建立複本 {0}",
        Msg::StatusFileTreeDuplicateFailed => "建立複本失敗：{0}",
        Msg::StatusSelectTreeEntryFirst => "請先選擇一個檔案樹項目",
        Msg::StatusSaveBeforeRename => "重新命名前請先儲存目前文件",
        Msg::StatusSaveBeforeMove => "移動前請先儲存被移動檔案中的未儲存變更",
        Msg::StatusWaitingDeleteConfirm => "等待刪除確認…",
        Msg::StatusDeleteCanceled => "已取消刪除",
        Msg::StatusAboutMarkion => "關於 Markion",
        Msg::StatusMarkdownReference => "Markdown 參考",
        Msg::StatusUpdateChecking => "正在檢查更新…",
        Msg::StatusUpdateUpToDate => "Markion 已是最新版本",
        Msg::StatusUpdateAvailable => "發現新版本：{0}",
        Msg::StatusUpdateCheckFailed => "檢查更新失敗：{0}",
        Msg::StatusUpdateDownloading => "正在下載並驗證 Markion {0}…",
        Msg::StatusUpdateInstallFailed => "自動更新失敗：{0}",
        Msg::StatusUpdateInstalledRestart => "更新已安裝，重新啟動 Markion 即可完成",
        Msg::StatusKeyboardShortcuts => "鍵盤快速鍵",
        Msg::StatusUndo => "已復原",
        Msg::StatusNothingToUndo => "沒有可復原的動作",
        Msg::StatusRedo => "已取消復原",
        Msg::StatusNothingToRedo => "沒有可取消復原的動作",
        Msg::StatusNoFormattingChange => "格式無變化",
        Msg::StatusNoTableAtCursor => "游標處沒有表格",
        Msg::StatusTableAlreadyFormatted => "表格已是格式化的",
        Msg::StatusWaitingConfirm => "等待確認…",
        Msg::StatusCanceled => "已取消",
        Msg::StatusExitingMarkion => "正在結束 Markion",
        Msg::StatusWaitingExitConfirm => "等待結束確認…",
        Msg::StatusExitCanceled => "已取消結束",
        Msg::StatusWaitingQuitConfirm => "等待結束確認…",
        Msg::StatusEditingFindQuery => "正在編輯尋找內容",
        Msg::StatusEditingReplacement => "正在編輯取代內容",
        Msg::StatusEditing => "編輯中",
        Msg::StatusIndentedSelection => "已增加縮排",
        Msg::StatusOutdentedSelection => "已減少縮排",
        Msg::StatusNothingToIndent => "沒有可縮排的內容",
        Msg::StatusNothingToOutdent => "沒有可減少縮排的內容",
        Msg::StatusNoEdit => "無編輯",
        Msg::StatusClipboardEmpty => "剪貼簿為空",
        Msg::StatusCopiedSelection => "已複製所選內容",
        Msg::StatusCopiedPreviewPlain => "已複製為純文字",
        Msg::StatusCopiedPreviewMarkdown => "已複製為 Markdown",
        Msg::StatusCopiedPreviewHtml => "已複製為 HTML",
        Msg::StatusCopiedLinkAddress => "已複製連結地址",
        Msg::StatusCodeCopied => "已複製程式碼",
        Msg::StatusPreviewSelectedAll => "已選取全部預覽文字",
        Msg::StatusNothingToCopy => "沒有可複製的內容",
        Msg::StatusCutSelection => "已剪下所選內容",
        Msg::StatusNothingToCut => "沒有可剪下的內容",
        Msg::StatusComposing => "輸入中",
        Msg::StatusSelectedTreeEntry => "已選擇檔案樹項目",
        Msg::StatusNoMatchSelected => "未選取符合項目",
        Msg::StatusReplacedCurrent => "已取代目前符合項目",
        Msg::StatusNoMatchesToReplace => "沒有可取代的符合項目",
        Msg::StatusFindQueryEmpty => "尋找內容為空",
        Msg::StatusNoMatches => "未找到符合項目",

        Msg::StatusFmtBold => "粗體",
        Msg::StatusFmtItalic => "斜體",
        Msg::StatusFmtInlineCode => "行內程式碼",
        Msg::StatusFmtLink => "插入連結",
        Msg::StatusFmtImage => "插入圖片",
        Msg::StatusFmtParagraph => "段落",
        Msg::StatusFmtHeading => "{0} 級標題",
        Msg::StatusFmtBulletedList => "無序清單",
        Msg::StatusFmtNumberedList => "有序清單",
        Msg::StatusFmtTaskList => "工作清單",
        Msg::StatusFmtBlockQuote => "引用",
        Msg::StatusFmtCodeBlock => "程式碼區塊",
        Msg::StatusFmtFormatTable => "格式化表格",
        Msg::StatusFmtAddRow => "新增表格列",
        Msg::StatusFmtDeleteRow => "刪除表格列",
        Msg::StatusFmtMoveRowUp => "上移表格列",
        Msg::StatusFmtMoveRowDown => "下移表格列",
        Msg::StatusFmtAddColumn => "新增表格欄",
        Msg::StatusFmtDeleteColumn => "刪除表格欄",
        Msg::StatusFocusModeOn => "專注模式已開啟",
        Msg::StatusFocusModeOff => "專注模式已關閉",
        Msg::StatusTypewriterModeOn => "打字機模式已開啟",
        Msg::StatusTypewriterModeOff => "打字機模式已關閉",
        Msg::StatusCodeLineNumbersOn => "程式碼行號已開啟",
        Msg::StatusCodeLineNumbersOff => "程式碼行號已關閉",
        Msg::StatusRegexFind => "正規表示式尋找",
        Msg::StatusLiteralFind => "字面尋找",
        Msg::StatusPreferences => "偏好設定",
        Msg::StatusWaitingPreferenceResetConfirm => "等待重設偏好設定確認…",
        Msg::StatusPreferencesReset => "偏好設定已重設",
        Msg::StatusPreviewAdaptiveWidthOn => "預覽自適應寬度已開啟",
        Msg::StatusPreviewAdaptiveWidthOff => "預覽自適應寬度已關閉",
        Msg::StatusSyncScrollOn => "同步捲動已開啟",
        Msg::StatusSyncScrollOff => "同步捲動已關閉",
        Msg::StatusShowHiddenFilesOn => "顯示隱藏檔案已開啟",
        Msg::StatusShowHiddenFilesOff => "顯示隱藏檔案已關閉",
        Msg::StatusShowCodeFilesOn => "顯示程式碼檔案已開啟",
        Msg::StatusShowCodeFilesOff => "顯示程式碼檔案已關閉",
        Msg::StatusStableVisualInlineOn => "行內語法保持隱藏",
        Msg::StatusStableVisualInlineOff => "編輯時顯示行內語法",
        Msg::StatusOpenInCurrentTabOn => "在目前分頁開啟已開啟",
        Msg::StatusOpenInCurrentTabOff => "在目前分頁開啟已關閉",
        Msg::StatusMarkdownAutoPairOn => "Markdown 自動配對已開啟",
        Msg::StatusMarkdownAutoPairOff => "Markdown 自動配對已關閉",
        Msg::StatusSilentSaveOn => "已開啟自動儲存到原檔案",
        Msg::StatusSilentSaveOff => "已關閉自動儲存到原檔案（僅保留還原快照）",
        Msg::StatusAutoSaveDelay => "自動儲存間隔：{0} 秒",
        Msg::StatusEditorFontSize => "原始碼字號：{0}",
        Msg::StatusRenderedFontSize => "閱讀字號：{0}",
        Msg::StatusParagraphSpacing => "段落間距：{0}",
        Msg::StatusCodeThemeLight => "程式碼高亮主題：淺色",
        Msg::StatusCodeThemeDark => "程式碼高亮主題：深色",
        Msg::StatusCodeWrapOn => "程式碼自動換行已開啟",
        Msg::StatusCodeWrapOff => "程式碼自動換行已關閉",
        Msg::StatusCodeFontSize => "程式碼字號：{0}",
        Msg::StatusCodeFontSizeFollowReading => "程式碼字號已跟隨閱讀字號",
        Msg::StatusPreferenceResetCanceled => "已取消重設偏好設定",
        Msg::StatusLanguageSet => "已設定語言",
        Msg::StatusRecentFilesCleared => "已清除最近檔案",

        Msg::StatusRecoveryFailed => "復原失敗：{0}",
        Msg::StatusOpened => "已開啟 {0}",
        Msg::StatusOpenFailed => "開啟失敗：{0}",
        Msg::StatusOpenedFolder => "已開啟資料夾 {0}",
        Msg::StatusWorkspaceFolderMissing => "資料夾已不可用：{0}",
        Msg::StatusOpenFolderFailed => "開啟資料夾失敗：{0}",
        Msg::StatusAutoSaved => "已自動儲存 {0}",
        Msg::StatusRecoverySaved => "已儲存復原副本 {0}",
        Msg::StatusAutoSaveFailed => "自動儲存失敗：{0}",
        Msg::StatusFindFailed => "尋找失敗：{0}",
        Msg::StatusPreferencesSaveFailed => "偏好設定儲存失敗：{0}",
        Msg::StatusSampleThemeSaveFailed => "範例佈景主題儲存失敗：{0}",
        Msg::StatusSaved => "已儲存 {0}",
        Msg::StatusSaveFailed => "儲存失敗：{0}",
        Msg::StatusGitSyncRunning => "正在同步筆記…",
        Msg::StatusGitSyncComplete => "備份與同步已完成",
        Msg::StatusGitSyncFailed => "備份與同步需要處理：{0}",
        Msg::StatusGitSyncNotConfigured => "目前工作區尚未開啟備份與同步",
        Msg::StatusGitSyncConfigured => "已為 {0} 開啟備份與同步",
        Msg::StatusGitIncoming => "有 {0} 項傳入更新可同步",
        Msg::StatusGitAuthenticationPaused => "背景檢查已暫停，請重新連線",
        Msg::StatusGitWorkspaceUpdating => "未儲存。請在同步結束後重試，或另存到其他資料夾。",
        Msg::DialogGitSyncSetupDetail => {
            "{0}\n\n分支：{1}\n目前 Git 變更：{2}\n\nMarkion 將包含已追蹤檔案，以及新的 Markdown、文字和支援的圖片。隱藏檔案、符號連結、巢狀儲存庫和其他二進位檔案需要檢查。"
        }
        Msg::DialogGitConflictDetail => "請選擇要為 {0} 保留的版本。解決所有衝突後即可完成合併。",
        Msg::StatusSaveCanceled => "已取消儲存",
        Msg::StatusExportCanceled => "已取消匯出",
        Msg::StatusChoosingExportLocation => "正在選擇 .{0} 匯出位置…",
        Msg::StatusFetchingExportImages => "正在擷取匯出所需的網路圖片…",
        Msg::StatusExported => "已匯出 {0}",
        Msg::StatusExportedEngine => "已匯出 {0}（pandoc 引擎）",
        Msg::StatusExportedBuiltin => "已匯出 {0}（內建匯出）",
        Msg::StatusExportedBuiltinPandocMissing => {
            "已匯出 {0}（內建簡易匯出——找不到 pandoc；安裝 pandoc 可獲得更高品質的輸出）"
        }
        Msg::StatusExportedBuiltinConversionFailed => "已匯出 {0}（內建簡易匯出——pandoc 轉換失敗）",
        Msg::StatusExportFailed => "匯出失敗：{0}",
        Msg::StatusPublishingOpening => "正在開啟本機微信公眾號發佈工作區…",
        Msg::StatusOrganizeRequiresSave => "請先儲存文件，再整理本機圖片。",
        Msg::StatusOrganizeNothingToDo => "沒有需要整理的本機圖片。",
        Msg::StatusOrganizeWaitingConfirm => "等待確認整理本機圖片…",
        Msg::StatusOrganizeCanceled => "已取消整理本機圖片。",
        Msg::StatusPublishingOpened => "已開啟本機微信公眾號發佈工作區",
        Msg::StatusPublishSetupFailed => "發佈工作區初始化失敗：{0}",
        Msg::StatusPublishLaunchFailed => "無法開啟預設瀏覽器：{0}",
        Msg::StatusCreated => "已建立 {0}",
        Msg::StatusCreateFileFailed => "建立檔案失敗：{0}",
        Msg::StatusCreateFolderFailed => "建立資料夾失敗：{0}",
        Msg::StatusRenamedTo => "已重新命名為 {0}",
        Msg::StatusRenameFailed => "重新命名失敗：{0}",
        Msg::StatusDeleted => "已刪除 {0}",
        Msg::StatusDeleteFailed => "刪除失敗：{0}",
        Msg::StatusShownInFileManager => "已在系統檔案管理員中顯示：{0}",
        Msg::StatusCopiedPath => "已複製路徑：{0}",
        Msg::StatusCopiedRelativePath => "已複製相對路徑：{0}",
        Msg::StatusCopyPathFailed => "無法複製路徑：{0}",
        Msg::StatusMovedTo => "已移動到 {0}",
        Msg::StatusMoveFailed => "無法移動：{0}",
        Msg::StatusMoveNameCollision => "目標位置已存在同名項目 {0}",
        Msg::StatusMoveInvalid => "無法將此項目放到該目標",
        Msg::StatusShowInFileManagerFailed => "在系統檔案管理員中顯示失敗：{0}",
        Msg::StatusTheme => "佈景主題：{0}",
        Msg::StatusSystemLightTheme => "淺色佈景主題：{0}",
        Msg::StatusSystemDarkTheme => "深色佈景主題：{0}",
        Msg::StatusMatches => "找到 {0} 個符合項目",
        Msg::StatusReplaceFailed => "取代失敗：{0}",
        Msg::StatusReplacedMatches => "已取代 {0} 處符合項目",
        Msg::StatusMatchPosition => "第 {0} 個，共 {1} 個符合項目（{2}:{3}）",
        Msg::StatusFilesVisible => "可見 {0} 個檔案",
        Msg::StatusFileMatches => "{0} 個符合檔案",

        Msg::DialogButtonOk => "確定",
        Msg::DialogButtonCancel => "取消",
        Msg::DialogButtonEnableGitSync => "開啟備份與同步",
        Msg::DialogButtonThisComputer => "此電腦的版本",
        Msg::DialogButtonRemoteVersion => "已同步的版本",
        Msg::DialogButtonFinishMerge => "完成並繼續同步",
        Msg::DialogButtonFinishAndPush => "完成並上傳",
        Msg::DialogButtonAbortMerge => "撤銷本次同步嘗試",
        Msg::DialogButtonDiscard => "放棄",
        Msg::DialogButtonDelete => "刪除",
        Msg::DialogButtonReset => "重設",
        Msg::DialogButtonRestore => "復原",
        Msg::DialogButtonSave => "儲存",
        Msg::DialogButtonDontSave => "不儲存",
        Msg::DialogButtonExitWithoutSaving => "不儲存結束",
        Msg::DialogButtonDiscardAndCloseTabs => "全部捨棄並關閉",
        Msg::DialogButtonKeepOpen => "保持開啟",
        Msg::DialogButtonDownloadAndInstall => "下載並安裝",
        Msg::DialogButtonDownloadUpdate => "下載新版本",
        Msg::DialogButtonDownloadManually => "手動下載",
        Msg::DialogButtonLater => "稍後",

        Msg::DialogAboutTitle => "關於 Markion",
        Msg::DialogMarkdownReferenceTitle => "Markdown 參考",
        Msg::DialogMarkdownReferenceTutorial => "墾荒學園 Markdown 教程",
        Msg::DialogAboutVersion => "版本：{0}",
        Msg::DialogAboutDescription => "一款使用 Rust 與 GPUI 打造的本機優先 Markdown 編輯器。",
        Msg::DialogAboutProjectWebsite => "專案網站",
        Msg::DialogAboutGithub => "GitHub",
        Msg::DialogAboutStarInvite => "覺得有用的話，歡迎給個 Star，謝謝！",
        Msg::DialogAboutStarLink => "在 GitHub 上 Star",
        Msg::DialogUpToDateTitle => "已是最新版本",
        Msg::DialogUpToDateDetail => "您正在使用最新版本的 Markion。",
        Msg::DialogUpdateAvailableTitle => "發現新版本",
        Msg::DialogUpdateAvailableDetail => "Markion {0} 已發布。",
        Msg::DialogUpdateCheckFailedTitle => "檢查更新失敗",
        Msg::DialogUpdateCheckFailedDetail => {
            "無法檢查更新：

{0}"
        }
        Msg::DialogUpdateSaveFirstTitle => "請先儲存變更",
        Msg::DialogUpdateSaveFirstDetail => "請儲存所有開啟的文件，然後重新檢查更新。",
        Msg::DialogUpdateInstallFailedTitle => "自動更新失敗",
        Msg::DialogUpdateInstallFailedDetail => {
            "Markion 無法下載、驗證或啟動更新：

{0}"
        }
        Msg::DialogUpdateInstalledTitle => "更新已安裝",
        Msg::DialogUpdateInstalledRestartDetail => {
            "新版本已安裝。重新啟動 Markion 即可使用新版本。"
        }
        Msg::DialogShortcutsTitle => "鍵盤快速鍵",
        Msg::DialogPreferencesTitle => "偏好設定",
        Msg::DialogPreferencesDetail => PREFERENCES_DETAIL_ZH_HANT,
        Msg::DialogRestoreTitle => "復原未儲存的文件？",
        Msg::DialogRestoreDetail => "Markion 發現了一個未儲存的復原檔案：\n{0}",
        Msg::DialogDiscardTitle => "放棄未儲存的變更？",
        Msg::DialogDiscardNewDetail => "新增文件而不儲存目前的變更。",
        Msg::DialogDiscardOpenDetail => "開啟其他文件而不儲存目前的變更。",
        Msg::DialogDiscardOpenTreeDetail => "開啟 {0} 而不儲存目前的變更。",
        Msg::DialogExitTitle => "結束前儲存變更？",
        Msg::DialogExitDetail => "有 {0} 個文件含未儲存的變更。",
        Msg::DialogCloseUnsavedTitle => "是否儲存對 {0} 的變更？",
        Msg::DialogCloseUnsavedDetail => "如果不儲存，這些變更將會遺失。",
        Msg::DialogCloseTabsDirtyTitle => "已保留未儲存的分頁",
        Msg::DialogCloseTabsDirtyDetail => {
            "已保留 {0} 個含未儲存變更的分頁。可逐個儲存後關閉，也可現在捨棄全部變更並關閉。"
        }
        Msg::DialogDeleteTitle => "刪除選取的檔案樹項目？",
        Msg::DialogDeleteDetail => "從磁碟刪除 {0}。",
        Msg::DialogDeleteFolderRecursiveTitle => "刪除資料夾及其所有內容？",
        Msg::DialogDeleteFolderRecursiveDetail => "資料夾 {0} 及其中的所有內容將被永久刪除。",
        Msg::DialogResetTitle => "重設偏好設定？",
        Msg::DialogResetDetail => {
            "佈景主題、專注模式、打字機模式、程式碼行號、預覽寬度以及側邊欄設定將還原為預設值。"
        }
        Msg::PromptOpenMarkdown => "開啟文件或圖片",
        Msg::PromptOpenFolder => "開啟資料夾",
        Msg::FileTypeMarkdown => "Markdown 文件",
        Msg::FileTypeStyledHtml => "HTML 文件",
        Msg::FileTypePlainHtml => "純 HTML 文件",
        Msg::FileTypePdf => "PDF 文件",
        Msg::FileTypeLatex => "LaTeX 文件",
        Msg::FileTypeDocx => "Word 文件（DOCX）",
        Msg::FileTypePng => "PNG 影像",
        Msg::FileTypeJpeg => "JPEG 影像",
        Msg::ItemImportDocx => "匯入 Word（.docx）",
        Msg::ItemCancelDocxImport => "取消 Word 匯入",
        Msg::PromptImportDocx => "匯入 Word 文件",
        Msg::ItemImportDocument => "匯入文件（.html / .odt / .epub）…",
        Msg::PromptImportDocument => "匯入 HTML、ODT 或 EPUB 文件",
        Msg::FileTypeImportableDocument => "可匯入文件（HTML、ODT、EPUB）",
        Msg::StatusDocImportReading => "正在轉換文件…",
        Msg::StatusDocImportFailed => "文件匯入失敗：{0}",
        Msg::StatusDocImportEmpty => "文件中未找到可轉換的文字內容",
        Msg::PromptSaveImportedMarkdown => "儲存匯入的 Markdown",
        Msg::StatusDocxImportReading => "正在轉換 Word 文件…",
        Msg::StatusDocxImportCanceled => "已取消 Word 匯入",
        Msg::StatusDocxImportFailed => "Word 匯入失敗：{0}",
        Msg::StatusDocxImportSaving => "正在儲存匯入的文件…",
        Msg::StatusDocxImportSavedOpenFailed => "匯入結果已儲存到 {0}，但無法開啟：{1}",
        Msg::StatusDocxImportSavedWithRemnants => "匯入結果已儲存到 {0}；以下暫存檔需要清理：{1}",
        Msg::StatusDocxImportDestinationOpen => "所選目標已在分頁中開啟：{0}",
        Msg::DocxErrorRead => "無法讀取所選檔案：{0}",
        Msg::DocxErrorSourceTooLarge => "DOCX 超過 20 MiB 來源檔案限制",
        Msg::DocxErrorMacroEnabled => "不支援啟用巨集的 Word 文件",
        Msg::DocxErrorEncrypted => "不支援加密的 Word 文件",
        Msg::DocxErrorLimitExceeded => "文件超過安全匯入限制",
        Msg::DocxErrorDeadline => "Word 轉換超過時間限制",
        Msg::DocxErrorEmpty => "找不到可復原的文件內容",
        Msg::DocxErrorInvalidDocument => "所選檔案不是有效且受支援的 DOCX 文件",
        Msg::DialogDocxImportTitle => "Word 匯入報告",
        Msg::DialogDocxImportSummary => {
            "已轉換 {0} 個段落、{1} 個表格、{2} 張圖片和 {3} 條註腳。\n診斷：{4} 條提示、{5} 處格式變更、{6} 處可能的內容遺失。\n\n{7}"
        }
        Msg::DialogButtonSaveImport => "另存為 Markdown",
        Msg::DialogButtonOpenImportedDraft => "開啟為未儲存文件",
        Msg::DocxImportDraftTooLarge => {
            "內嵌圖片超出未儲存文件的大小限制。另存為 Markdown 可將圖片儲存在單獨的資料夾中。"
        }
        Msg::DialogButtonContinueImport => "確認內容遺失並繼續",
        Msg::DiagnosticInfo => "提示",
        Msg::DiagnosticFormattingLoss => "格式變更",
        Msg::DiagnosticContentLoss => "可能的內容遺失",
        Msg::DocxDiagLayoutNormalized => "頁面配置已按 Markdown 正規化",
        Msg::DocxDiagHeadingDepthReduced => "標題層級已降低",
        Msg::DocxDiagNumberingNormalized => "清單編號已正規化",
        Msg::DocxDiagUnsafeHyperlink => "已略過不安全的連結",
        Msg::DocxDiagMissingBookmark => "書籤目標不存在",
        Msg::DocxDiagMergedTableHtml => "合併儲存格表格已保留為 HTML",
        Msg::DocxDiagComplexTableSimplified => "複雜表格已簡化",
        Msg::DocxDiagFloatingImageNormalized => "浮動圖片已轉換為行內圖片",
        Msg::DocxDiagMissingImage => "圖片遺失",
        Msg::DocxDiagUnsupportedImage => "不支援此圖片格式",
        Msg::DocxDiagUnsupportedEquation => "無法表示此公式",
        Msg::DocxDiagRevisionsAccepted => "修訂已按接受後的檢視匯入",
        Msg::DocxDiagAmbiguousRevision => "修訂內容存在歧義",
        Msg::DocxDiagUnsupportedContent => "已略過不支援的文件內容",
        Msg::DocxDiagExternalResourceBlocked => "已封鎖外部資源",
        Msg::DocxDiagFieldResultPreserved => "功能變數結果已保留為可見文字",

        Msg::SummaryFilesUnit => "個檔案",
        Msg::SummaryMatchesUnit => "個符合項目",

        Msg::FileTreeFilterPlaceholder => "篩選檔案",
        Msg::FileTreeFilterActive => "篩選：{0}",
        Msg::FileTreeWorkspaceFallback => "工作區",
        Msg::FileTreeMoreHidden => "……還有 {0} 項（篩選以縮小範圍）",
        Msg::FileTreeEmptyState => "開啟一個 Markdown 或文字檔案即可在此處查看。",
        Msg::FileTreeRecentWorkspaces => "最近的資料夾",
        Msg::FileTreeContextOpen => "開啟",
        Msg::FileTreeContextOpenInNewTab => "在新分頁中開啟",
        Msg::FileTreeContextCreateFile => "新增檔案",
        Msg::FileTreeContextCreateFolder => "新增資料夾",
        Msg::FileTreeContextRename => "重新命名",
        Msg::FileTreeContextDuplicate => "建立複本",
        Msg::FileTreeDuplicateMarker => "複本",
        Msg::FileTreeContextDelete => "刪除",
        Msg::FileTreeContextShowInFileManager => "在系統檔案管理員中顯示",
        Msg::FileTreeContextCopyPath => "複製路徑",
        Msg::FileTreeContextCopyRelativePath => "複製相對路徑",
        Msg::FileTreeContextRefresh => "重新整理",
        Msg::FileTreeContextFilterFiles => "篩選檔案",
        Msg::FileTreeNamePromptLabel => "名稱",
        Msg::StatusNamingEntry => "輸入名稱後按 Enter 確認（Esc 取消）",
        Msg::StatusNameRequired => "名稱不能為空",

        Msg::PrefOn => "開",
        Msg::PrefOff => "關",
        Msg::PrefSidebarHidden => "隱藏",
        Msg::CustomThemeLabel => "{0}（自訂）",

        Msg::PrefPanelTitle => "偏好設定",
        Msg::PrefPanelThemeSection => "佈景主題",
        Msg::PrefPanelFollowSystemAppearance => "跟隨系統外觀",
        Msg::PrefPanelSystemLightTheme => "淺色佈景主題",
        Msg::PrefPanelSystemDarkTheme => "深色佈景主題",
        Msg::PrefPanelLanguageSection => "語言",
        Msg::PrefPanelOtherSection => "其他",
        Msg::PrefPanelStartupSection => "啟動",
        Msg::PrefPanelStartupRestore => "還原上次工作階段",
        Msg::PrefPanelStartupBlank => "新增空白文件",
        Msg::PrefPanelStartupFile => "開啟指定檔案…",
        Msg::PrefPanelStartupFolder => "開啟指定資料夾…",
        Msg::PrefPanelStartupHint => "變更將在下次啟動 Markion 時生效。",
        Msg::StatusConfiguredStartupUnavailable => {
            "啟動路徑無法使用。請在「偏好設定 → 一般」中檢查選擇。"
        }
        Msg::QuickOpen => "快速開啟",
        Msg::QuickCommands => "命令",
        Msg::QuickHeadings => "標題",
        Msg::QuickNoMatches => "沒有符合項目",
        Msg::QuickPin => "收藏目前工作區",
        Msg::QuickUnpin => "取消工作區收藏",
        Msg::QuickPinned => "已收藏",
        Msg::RememberReading => "記住閱讀位置",
        Msg::ForgetReading => "清除閱讀位置",
        Msg::ReturnToPlace => "返回上一位置",
        Msg::LongForm => "中文長文",
        Msg::Measure => "行寬",
        Msg::OriginalWidth => "標準行寬",
        Msg::TryStyle => "試用預設",
        Msg::WritingSample => {
            "清晨，第一班列車駛過江面。陽光落在車窗上，對岸的街道漸漸熱鬧起來。The city wakes up.\n晨間筆記 · 07:30"
        }
        Msg::Immersive => "沉浸寫作",
        Msg::ExitImmersive => "退出沉浸寫作",
        Msg::FindPreference => "搜尋偏好設定",
        Msg::NoPreference => "沒有符合的設定",
        Msg::PrefPanelTypographySection => "文件排版",
        Msg::PrefPanelAutoSaveSection => "自動儲存",
        Msg::PrefPanelGitSection => "備份與同步",
        Msg::PrefPanelGitBackgroundCheck => "在背景檢查目前工作區的更新",
        Msg::PrefPanelSilentSave => "自動儲存到原檔案",
        Msg::PrefPanelAutoSaveDelay => "閒置間隔",
        Msg::PrefPanelEditorFontSize => "原始碼字號",
        Msg::PrefPanelRenderedFontSize => "閱讀字號",
        Msg::PrefPanelParagraphSpacing => "段落間距",
        Msg::PrefPanelEditorFontFamily => "原始碼字體",
        Msg::PrefPanelRenderedFontFamily => "閱讀字體",
        Msg::PrefPanelCodeFontFamily => "程式碼字體",
        Msg::PrefPanelFontFollowTheme => "跟隨主題({0})",
        Msg::PrefPanelFontFollowThemeAction => "跟隨主題",
        Msg::PrefPanelFontChangeAction => "變更…",
        Msg::PrefPanelFontNotInstalled => "本機未安裝該字體,將使用後備字體",
        Msg::StatusFontFamilyApplied => "{0}:{1}",
        Msg::StatusFontFamilyFollowTheme => "{0}跟隨主題",
        Msg::PrefPanelFocusMode => "專注模式",
        Msg::PrefPanelTypewriterMode => "打字機模式",
        Msg::PrefPanelCodeLineNumbers => "程式碼行號",
        Msg::PrefCompactSpacing => "緊湊間距",
        Msg::PrefVisualSourceLines => "視覺編輯顯示原始碼行號",
        Msg::PrefReadOutlineFollow => "閱讀時大綱跟隨捲動",
        Msg::StatusReadingUnits => "正文 {0} 字詞（漢字與單詞，不含程式碼區塊）",
        Msg::StatusSourceCounts => "原文 · {0}",
        Msg::PrefPanelCodeSection => "程式碼區塊",
        Msg::PrefPanelCodeTheme => "程式碼高亮主題",
        Msg::PrefPanelCodeThemeLight => "淺色",
        Msg::PrefPanelCodeThemeDark => "深色",
        Msg::PrefPanelCodeWrap => "長行自動換行",
        Msg::PrefPanelVisualCodeFolding => "允許摺疊程式碼（視覺化編輯）",
        Msg::PrefPanelCodeFontSize => "程式碼字號",
        Msg::PrefPanelCodeFontFollowReading => "跟隨閱讀字號",
        Msg::PrefPanelPreviewAdaptiveWidth => "預覽自適應寬度",
        Msg::PrefPanelSyncScroll => "同步捲動",
        Msg::PrefPanelShowHiddenFiles => "顯示隱藏的資料夾/檔案",
        Msg::PrefPanelShowCodeFiles => "顯示程式碼檔案",
        Msg::EditorPlaceholderSource => "開始輸入...",
        Msg::PrefPanelStableVisualInline => "編輯時保持隱藏行內語法",
        Msg::VisualInlineEditLink => "編輯連結",
        Msg::VisualInlineEditFormula => "編輯公式",
        Msg::VisualInlineFormulaLabel => "公式",
        Msg::VisualInlineEditSource => "編輯原始碼",
        Msg::VisualInlineSourceLabel => "原始碼",
        Msg::PrefPanelOpenInCurrentTab => "在目前分頁開啟文件",
        Msg::PrefPanelSingleInstance => "單一執行個體模式",
        Msg::PrefPanelMarkdownAutoPair => "Markdown 自動配對",
        Msg::PrefPanelSlashCommands => "輸入 / 顯示快捷命令",
        Msg::PrefPanelSelectionToolbar => "選取文字時顯示格式工具列",
        Msg::PrefPanelPunctuationAdjacentBold => "粗體含標點無需空格",
        Msg::PrefPanelSidebar => "側邊欄",
        Msg::PrefPanelOutlinePosition => "大綱位置",
        Msg::PrefPanelOutlineLeft => "左側",
        Msg::PrefPanelOutlineRight => "右側",
        Msg::PrefPanelHeadingMenu => "標題選單",
        Msg::PrefPanelHeadingMenuThree => "H1–H5",
        Msg::PrefPanelHeadingMenuSix => "H1–H6",
        Msg::PrefPanelClose => "關閉",
        Msg::PrefPanelTabGeneral => "一般",
        Msg::PrefPanelTabAppearance => "外觀",
        Msg::PrefPanelTabShortcuts => "快速鍵",
        Msg::PrefPanelTabExport => "匯出",
        Msg::PrefExportEngineSection => "匯出引擎",
        Msg::PrefExportBackendBuiltin => "內建寫入器（預設）",
        Msg::PrefExportBackendPandoc => "Pandoc",
        Msg::PrefExportPandocProbing => "正在偵測 pandoc…",
        Msg::PrefExportPandocFound => "已在此系統上偵測到 pandoc",
        Msg::PrefExportPandocMissing => "找不到 pandoc——匯出將回退到內建寫入器",
        Msg::PrefExportPandocSection => "Pandoc 選項",
        Msg::PrefExportPandocPath => "pandoc 程式路徑",
        Msg::PrefExportPandocPathAuto => "自動（系統 PATH）",
        Msg::PrefExportReferenceDoc => "Word 樣式參考範本",
        Msg::PrefExportReferenceDocBundled => "內建範本",
        Msg::PrefExportBrowseAction => "瀏覽…",
        Msg::PrefExportResetAction => "重設",
        Msg::PrefExportPdfEngine => "PDF 引擎",
        Msg::PrefExportDocxSection => "Word（DOCX）",
        Msg::PrefExportDocxPageSize => "頁面大小",
        Msg::PrefExportDocxToc => "目錄（pandoc）",
        Msg::PrefExportDocxImages => "圖片",
        Msg::PrefExportDocxImagesEmbed => "嵌入圖片",
        Msg::PrefExportDocxImagesText => "圖片匯出為文字",
        Msg::PrefExportPdfSection => "PDF",
        Msg::PrefExportPdfPageSize => "頁面大小",
        Msg::PrefExportPdfMargin => "頁邊距（公釐）",
        Msg::PrefExportPdfToc => "目錄",
        Msg::PrefExportPdfPageNumbers => "頁碼",
        Msg::PrefExportPickPandocTitle => "選擇 pandoc 程式",
        Msg::PrefExportPickReferenceTitle => "選擇 Word 樣式參考範本",
        Msg::PrefExportPickReferenceFilter => "Word 文件",
        Msg::StatusExportBackendBuiltin => "PDF/Word 匯出將使用內建寫入器",
        Msg::StatusExportBackendPandoc => "PDF/Word 匯出將使用 pandoc",
        Msg::StatusExportPandocPathReset => "pandoc 路徑已重設為系統 PATH",
        Msg::StatusExportPandocPathSet => "pandoc 程式路徑已設為 {0}",
        Msg::StatusExportReferenceDocSet => "Word 樣式參考範本已設為 {0}",
        Msg::StatusExportReferenceDocReset => "Word 樣式參考範本已重設為內建預設",
        Msg::ShortcutCapturePrompt => "請按下按鍵…（Esc 取消）",
        Msg::ShortcutErrorNotAssignable => "此按鍵無法指派，請加上修飾鍵或使用 F1–F12。",
        Msg::ShortcutErrorConflict => "已被「{0}」占用",
        Msg::ShortcutResetAction => "重設",
        Msg::StatusShortcutUpdated => "快速鍵已設定為 {0}",
        Msg::StatusShortcutReset => "快速鍵已恢復預設",
        Msg::DiagramLoading => "正在算繪圖表…",
        Msg::DiagramZoomHint => "點擊放大",
        Msg::DiagramUnsupported => "不支援此圖表格式。",
        Msg::DiagramInputTooLarge => "圖表原始碼超過大小限制。",
        Msg::DiagramInvalidSource => "圖表原始碼無效。",
        Msg::DiagramUnsafeOutput => "基於安全考量，圖表輸出已被封鎖。",
        Msg::DiagramRenderFailed => "圖表算繪失敗。",
        Msg::MathRendering => "正在算繪公式…",
        Msg::MathInvalid => "公式無效。",
        Msg::MathTooLarge => "公式超過算繪大小限制。",
        Msg::MathUnsupported => "公式包含不支援的記法或字形。",
        Msg::MathRenderFailed => "公式算繪失敗。",
        Msg::EditSource => "編輯原始碼",
        Msg::TitleModified => "已修改",
        Msg::TitleSaved => "已儲存",
        Msg::StatusSavedLocally => "已儲存至本機",
        Msg::TooltipMinimizeWindow => "最小化",
        Msg::TooltipMaximizeWindow => "最大化",
        Msg::TooltipRestoreWindow => "還原",
        Msg::TooltipCloseWindow => "關閉",
    }
}

const PREFERENCES_DETAIL_ZH_HANT: &str = "佈景主題：{0}\n專注模式：{1}\n打字機模式：{2}\n程式碼行號：{3}\n預覽自適應寬度：{4}\n側邊欄：{5}\n原始碼字號：{6}\n閱讀字號：{7}\n段落間距：{8}\n自動儲存到原檔案：{12}\n自動儲存間隔：{13} 秒\n\n偏好設定：{9}\n佈景主題目錄：{10}\n已安裝自訂佈景主題：{11}\n行距: {14}%";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn substitute(template: &str, args: &[&str]) -> String {
    if !template.contains('{') {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len());
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '{' {
            out.push(ch);
            continue;
        }
        // Collect digits until '}'.
        let mut index_str = String::new();
        let mut closed = false;
        while let Some(&next) = chars.peek() {
            if next == '}' {
                chars.next();
                closed = true;
                break;
            }
            if next.is_ascii_digit() {
                index_str.push(next);
                chars.next();
            } else {
                break;
            }
        }
        if closed {
            if let Ok(index) = index_str.parse::<usize>()
                && let Some(value) = args.get(index)
            {
                out.push_str(value);
                continue;
            }
            // Unknown index / missing arg: keep the original token verbatim.
            out.push('{');
            out.push_str(&index_str);
            out.push('}');
        } else {
            // Not a valid placeholder; emit the brace literally.
            out.push('{');
            out.push_str(&index_str);
        }
    }
    out
}

#[cfg(test)]
pub(crate) fn assert_template_parity(english: &str, translated: &str) {
    let placeholders = |text: &str| {
        let pattern = regex::Regex::new(r"\{\d+\}").expect("placeholder pattern");
        pattern
            .find_iter(text)
            .map(|value| value.as_str().to_owned())
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(
        placeholders(english),
        placeholders(translated),
        "placeholder mismatch: {english:?} / {translated:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn korean_auxiliary_catalogs_preserve_placeholders() {
        for message in [
            ContextMenuMsg::Paragraph,
            ContextMenuMsg::Heading,
            ContextMenuMsg::Table,
            ContextMenuMsg::Image,
            ContextMenuMsg::Block,
            ContextMenuMsg::Insert,
            ContextMenuMsg::ScaleImage,
            ContextMenuMsg::Copy,
            ContextMenuMsg::Cut,
            ContextMenuMsg::Duplicate,
            ContextMenuMsg::Delete,
            ContextMenuMsg::MoveUp,
            ContextMenuMsg::MoveDown,
            ContextMenuMsg::AddBelow,
            ContextMenuMsg::ImageAlt,
            ContextMenuMsg::ImageUrl,
            ContextMenuMsg::CalloutNote,
            ContextMenuMsg::CalloutTip,
            ContextMenuMsg::CalloutImportant,
            ContextMenuMsg::CalloutWarning,
            ContextMenuMsg::CalloutCaution,
            ContextMenuMsg::FormatBlock,
            ContextMenuMsg::AddDividerBelow,
            ContextMenuMsg::AddTableBelow,
            ContextMenuMsg::InsertBelow,
            ContextMenuMsg::WrapTableInQuote,
            ContextMenuMsg::DuplicateTable,
            ContextMenuMsg::EqualizeColumnWidths,
        ] {
            let korean = context_menu_t(Language::Ko, message);
            assert!(!korean.is_empty());
            assert_template_parity(context_menu_t(Language::En, message), korean);
        }
        for message in [
            ImageMsg::Tab,
            ImageMsg::Policies,
            ImageMsg::LocalFiles,
            ImageMsg::Clipboard,
            ImageMsg::RemoteFiles,
            ImageMsg::Keep,
            ImageMsg::Copy,
            ImageMsg::Save,
            ImageMsg::Download,
            ImageMsg::Upload,
            ImageMsg::Resources,
            ImageMsg::Directory,
            ImageMsg::ResolvedDirectory,
            ImageMsg::Provider,
            ImageMsg::Disabled,
            ImageMsg::PicGoHttp,
            ImageMsg::PicGoCore,
            ImageMsg::CustomCommand,
            ImageMsg::Endpoint,
            ImageMsg::Program,
            ImageMsg::ConfigFile,
            ImageMsg::Arguments,
            ImageMsg::Timeout,
            ImageMsg::TestUpload,
            ImageMsg::ChooseFile,
            ImageMsg::InsertFile,
            ImageMsg::InsertUrl,
            ImageMsg::UploadSelected,
            ImageMsg::SaveSelected,
            ImageMsg::UploadDocument,
            ImageMsg::SaveDocument,
            ImageMsg::EditImage,
            ImageMsg::Width,
            ImageMsg::Alignment,
            ImageMsg::EditSource,
        ] {
            let korean = image_t(Language::Ko, message);
            assert!(!korean.is_empty());
            assert_template_parity(image_t(Language::En, message), korean);
        }
        for message in [
            TableMsg::InsertAbove,
            TableMsg::InsertBelow,
            TableMsg::InsertLeft,
            TableMsg::InsertRight,
            TableMsg::MoveUp,
            TableMsg::MoveDown,
            TableMsg::MoveLeft,
            TableMsg::MoveRight,
            TableMsg::AlignLeft,
            TableMsg::AlignCenter,
            TableMsg::AlignRight,
            TableMsg::Duplicate,
            TableMsg::ClearContents,
            TableMsg::DeleteRow,
            TableMsg::DeleteColumn,
            TableMsg::AddRow,
            TableMsg::AddColumn,
            TableMsg::TableUpdated,
        ] {
            let korean = table_t(Language::Ko, message);
            assert!(!korean.is_empty());
            assert_template_parity(table_t(Language::En, message), korean);
        }
        for message in [
            ImageRecoveryMsg::Operations,
            ImageRecoveryMsg::Recovery,
            ImageRecoveryMsg::Cancel,
            ImageRecoveryMsg::Discard,
            ImageRecoveryMsg::CopyUrl,
            ImageRecoveryMsg::RevealFile,
        ] {
            let korean = image_recovery_t(Language::Ko, message);
            assert!(!korean.is_empty());
            assert_template_parity(image_recovery_t(Language::En, message), korean);
        }
        for message in [
            BlockGripMsg::ShowMenu,
            BlockGripMsg::AddBelow,
            BlockGripMsg::CopyBlock,
            BlockGripMsg::CopySelection,
            BlockGripMsg::Html,
            BlockGripMsg::Footnote,
            BlockGripMsg::DefinitionList,
            BlockGripMsg::TableOfContents,
            BlockGripMsg::LinkReference,
        ] {
            let korean = block_grip_t(Language::Ko, message);
            assert!(!korean.is_empty());
            assert_template_parity(block_grip_t(Language::En, message), korean);
        }
        for message in [
            AdvancedMsg::FoldCode,
            AdvancedMsg::ExpandCode,
            AdvancedMsg::CodeLines,
        ] {
            let korean = advanced_t(Language::Ko, message);
            assert!(!korean.is_empty());
            assert_template_parity(advanced_t(Language::En, message), korean);
        }
        for message in [
            StartupFailureMsg::Title,
            StartupFailureMsg::RendererLinux,
            StartupFailureMsg::RendererGeneric,
            StartupFailureMsg::SoftwareFallbackFailed,
            StartupFailureMsg::Generic,
            StartupFailureMsg::Details,
            StartupFailureMsg::LogDirectory,
        ] {
            assert_template_parity(
                &startup_failure_tf(Language::En, message, &[]),
                &startup_failure_tf(Language::Ko, message, &[]),
            );
        }
        for message in [
            ImageStatusMsg::NoAtSelection,
            ImageStatusMsg::NoEligible,
            ImageStatusMsg::Processing,
            ImageStatusMsg::Summary,
            ImageStatusMsg::GenericProcessing,
            ImageStatusMsg::TargetChanged,
            ImageStatusMsg::WorkspaceBusy,
            ImageStatusMsg::OperationFailed,
        ] {
            assert_template_parity(
                &image_status_tf(Language::En, message, &[]),
                &image_status_tf(Language::Ko, message, &[]),
            );
        }
    }

    #[test]
    fn korean_locale_aliases_and_native_name_are_stable() {
        for code in ["ko", "ko-kr", "kor", "korean", "한국어", " KO-KR "] {
            assert_eq!(Language::from_code(code), Language::Ko);
        }
        assert_eq!(Language::Ko.code(), "ko");
        assert_eq!(Language::Ko.native_name(), "한국어");
        assert!(Language::all().contains(&Language::Ko));
        let preferences = crate::model::AppPreferences {
            language: Language::Ko.code().into(),
            ..Default::default()
        };
        let saved = crate::storage::render_app_preferences(&preferences);
        let loaded = crate::storage::parse_app_preferences(&saved).unwrap();
        assert_eq!(Language::from_code(&loaded.language), Language::Ko);
    }

    #[test]
    fn p0_workflow_catalog_is_complete_for_every_language() {
        let messages = [
            P0Msg::SaveBeforeImage,
            P0Msg::ImagePartialFailure,
            P0Msg::ChooseReplacementImage,
            P0Msg::UnsupportedImage,
            P0Msg::ImageSourceAmbiguous,
            P0Msg::ImageReplaceFailed,
            P0Msg::DroppedImageReadFailed,
            P0Msg::ExternalReloaded,
            P0Msg::ExternalConflict,
            P0Msg::ExternalMissing,
            P0Msg::ExternalDialogTitle,
            P0Msg::ExternalDialogDetail,
            P0Msg::Reload,
            P0Msg::Overwrite,
            P0Msg::SaveCopy,
            P0Msg::WaitingExternalDecision,
            P0Msg::ExternalOverwritten,
            P0Msg::ExternalReloadDiscarded,
            P0Msg::EditingLink,
            P0Msg::LinkUrlRequired,
            P0Msg::LinkStale,
            P0Msg::EditLink,
            P0Msg::LinkText,
            P0Msg::LinkUrl,
            P0Msg::OptionalTitle,
            P0Msg::Apply,
            P0Msg::Left,
            P0Msg::Center,
            P0Msg::Right,
            P0Msg::Replace,
            P0Msg::MissingImage,
            P0Msg::IntegrityMutationRejected,
        ];
        for language in Language::all() {
            for message in messages {
                assert!(!p0_t(*language, message).trim().is_empty());
                if *language == Language::Ko {
                    assert_template_parity(p0_t(Language::En, message), p0_t(*language, message));
                }
            }
        }
        assert_eq!(
            p0_tf(Language::En, P0Msg::ImageReplaceFailed, &["boom"]),
            "Could not replace image: boom"
        );
    }

    #[test]
    fn startup_failure_catalog_is_complete_for_every_language() {
        let messages = [
            StartupFailureMsg::Title,
            StartupFailureMsg::RendererLinux,
            StartupFailureMsg::RendererGeneric,
            StartupFailureMsg::SoftwareFallbackFailed,
            StartupFailureMsg::Generic,
            StartupFailureMsg::Details,
            StartupFailureMsg::LogDirectory,
        ];
        for language in Language::all() {
            for message in messages {
                let text = startup_failure_tf(*language, message, &["ARG"]);
                assert!(!text.trim().is_empty(), "{language:?} {message:?}");
                assert!(
                    !text.contains("{0}"),
                    "{language:?} {message:?} keeps a placeholder"
                );
            }
            for message in [
                StartupFailureMsg::RendererLinux,
                StartupFailureMsg::Details,
                StartupFailureMsg::LogDirectory,
            ] {
                assert!(
                    startup_failure_tf(*language, message, &["ARG"]).contains("ARG"),
                    "{language:?} {message:?} drops its argument"
                );
            }
            // The remediation commands are literal and must survive translation.
            let linux = startup_failure_tf(*language, StartupFailureMsg::RendererLinux, &["ARG"]);
            for literal in [
                "mesa-vulkan-drivers",
                "vulkan-swrast",
                "VK_DRIVER_FILES",
                "VK_ICD_FILENAMES",
                "VK_LOADER_DRIVERS_DISABLE",
                "VK_LOADER_LAYERS_DISABLE",
                "MARKION_SOFTWARE_VULKAN=1",
                "OpenGL",
                "DEB",
                "AppImage",
            ] {
                assert!(linux.contains(literal), "{language:?} lacks {literal}");
            }
        }
    }

    #[test]
    fn p1_reliability_and_block_catalog_is_complete_for_every_language() {
        let messages = [
            P1Msg::RecoveryManagerTitle,
            P1Msg::RecoveryManagerDetail,
            P1Msg::RestoreAll,
            P1Msg::DiscardAll,
            P1Msg::RecoveryUntitled,
            P1Msg::RecoveryUnchanged,
            P1Msg::RecoveryModified,
            P1Msg::RecoveryMissing,
            P1Msg::RecoveryUnknown,
            P1Msg::RecoveryUnreadable,
            P1Msg::KeepForLater,
            P1Msg::RecoveryRestored,
            P1Msg::RecoveryDiscarded,
            P1Msg::RecoverySomeFailed,
            P1Msg::SlashCommands,
            P1Msg::NoCommands,
            P1Msg::TextBlock,
            P1Msg::Heading,
            P1Msg::BulletedList,
            P1Msg::NumberedList,
            P1Msg::TaskList,
            P1Msg::Quote,
            P1Msg::CodeBlock,
            P1Msg::Divider,
            P1Msg::Table,
            P1Msg::TurnInto,
            P1Msg::DuplicateBlock,
            P1Msg::DeleteBlock,
            P1Msg::MoveUp,
            P1Msg::MoveDown,
            P1Msg::BlockStale,
            P1Msg::BlockUnsupported,
            P1Msg::BlockMoved,
            P1Msg::BlockDuplicated,
            P1Msg::BlockDeleted,
            P1Msg::DragBlock,
            P1Msg::Close,
            P1Msg::TextAndHeadings,
            P1Msg::Lists,
            P1Msg::EmojiShortcodes,
            P1Msg::NoEmojiMatches,
        ];
        assert_eq!(messages.len(), 41);
        for language in Language::all() {
            for message in messages {
                assert!(!p1_t(*language, message).trim().is_empty());
                if *language == Language::Ko {
                    assert_template_parity(p1_t(Language::En, message), p1_t(*language, message));
                }
            }
        }
        assert_eq!(p1_tf(Language::En, P1Msg::Heading, &["2"]), "Heading 2");
        assert_eq!(
            p1_tf(Language::En, P1Msg::RecoveryUnreadable, &["bad data"]),
            "Unreadable recovery: bad data"
        );
    }

    #[test]
    fn language_round_trips_through_its_code() {
        for &lang in Language::all() {
            assert_eq!(Language::from_code(lang.code()), lang);
        }
    }

    #[test]
    fn language_from_code_accepts_common_aliases() {
        // Simplified-Chinese aliases.
        assert_eq!(Language::from_code("zh"), Language::ZhHans);
        assert_eq!(Language::from_code("zh-CN"), Language::ZhHans);
        assert_eq!(Language::from_code("ZH"), Language::ZhHans);
        assert_eq!(Language::from_code("zh-hans"), Language::ZhHans);
        assert_eq!(Language::from_code("chinese"), Language::ZhHans);
        // Traditional-Chinese aliases.
        assert_eq!(Language::from_code("zh-hant"), Language::ZhHant);
        assert_eq!(Language::from_code("zh-tw"), Language::ZhHant);
        assert_eq!(Language::from_code("cht"), Language::ZhHant);
        assert_eq!(Language::from_code("traditional chinese"), Language::ZhHant);
        assert_eq!(Language::from_code("ja"), Language::Ja);
        assert_eq!(Language::from_code("JP"), Language::Ja);
        assert_eq!(Language::from_code("japanese"), Language::Ja);
        assert_eq!(Language::from_code("fr"), Language::Fr);
        assert_eq!(Language::from_code("francais"), Language::Fr);
        assert_eq!(Language::from_code("french"), Language::Fr);
        assert_eq!(Language::from_code("de"), Language::De);
        assert_eq!(Language::from_code("deutsch"), Language::De);
        assert_eq!(Language::from_code("german"), Language::De);
        assert_eq!(Language::from_code("es"), Language::Es);
        assert_eq!(Language::from_code("espanol"), Language::Es);
        assert_eq!(Language::from_code("spanish"), Language::Es);
        assert_eq!(Language::from_code(""), Language::En);
        assert_eq!(Language::from_code("klingon"), Language::En);
    }

    #[test]
    fn shortcut_platform_defaults_to_the_build_target() {
        assert_eq!(
            ShortcutPlatform::current(),
            if cfg!(target_os = "macos") {
                ShortcutPlatform::MacOS
            } else {
                ShortcutPlatform::WindowsLinux
            }
        );
        assert_eq!(
            ShortcutPlatform::WindowsLinux.label(Language::ZhHans),
            "Windows/Linux"
        );
        assert_eq!(ShortcutPlatform::MacOS.label(Language::Ja), "macOS");
    }

    fn assert_shortcut_action(
        catalog: &ShortcutCatalog,
        category: ShortcutCategory,
        action_label: &str,
        windows_linux: &[&str],
        macos: &[&str],
    ) {
        let section = catalog.section(category).expect("shortcut category");
        let action = section
            .actions
            .iter()
            .find(|action| action.label == action_label)
            .unwrap_or_else(|| panic!("missing shortcut action: {action_label}"));
        assert_eq!(
            action.combinations(ShortcutPlatform::WindowsLinux),
            windows_linux
        );
        assert_eq!(action.combinations(ShortcutPlatform::MacOS), macos);
    }

    #[test]
    fn shortcut_catalog_is_complete_and_platform_explicit_for_every_language() {
        for &language in Language::all() {
            let catalog = shortcut_catalog(language, 3);
            assert_eq!(catalog.sections.len(), ShortcutCategory::ALL.len());
            for (section, category) in catalog.sections.iter().zip(ShortcutCategory::ALL) {
                assert_eq!(section.category, category);
                assert!(!section.label.is_empty());
                assert!(!section.actions.is_empty());
                for action in &section.actions {
                    assert!(!action.label.is_empty());
                    for platform in ShortcutPlatform::ALL {
                        let combinations = action.combinations(platform);
                        assert!(!combinations.is_empty());
                        assert!(combinations.iter().all(|shortcut| {
                            !shortcut.contains("Secondary")
                                && !shortcut.contains("|---")
                                && !shortcut.starts_with('+')
                        }));
                    }
                }
            }
        }
    }

    #[test]
    fn shortcut_catalog_documents_both_redo_aliases() {
        for &language in Language::all() {
            for heading_depth in [5, 6] {
                let catalog = shortcut_catalog(language, heading_depth);
                let editing = catalog
                    .section(ShortcutCategory::Editing)
                    .expect("editing shortcut category");
                for platform in ShortcutPlatform::ALL {
                    let combinations: Vec<&str> = editing
                        .actions
                        .iter()
                        .filter(|action| action.ids().contains(&"redo"))
                        .flat_map(|action| action.combinations(platform).iter().copied())
                        .filter(|combo| {
                            *combo
                                != match platform {
                                    ShortcutPlatform::WindowsLinux => "Ctrl+Z",
                                    ShortcutPlatform::MacOS => "Cmd+Z",
                                }
                        })
                        .collect();
                    let expected: &[&str] = match platform {
                        ShortcutPlatform::WindowsLinux => &["Ctrl+Y", "Ctrl+Shift+Z"],
                        ShortcutPlatform::MacOS => &["Cmd+Y", "Cmd+Shift+Z"],
                    };
                    assert_eq!(combinations, expected);
                }
            }
        }
    }

    #[test]
    fn english_shortcut_catalog_lists_core_workflows() {
        let catalog = shortcut_catalog(Language::En, 3);
        assert_shortcut_action(
            &catalog,
            ShortcutCategory::Files,
            "Save",
            &["Ctrl+S"],
            &["Cmd+S"],
        );
        assert_shortcut_action(
            &catalog,
            ShortcutCategory::View,
            "Source/Split Preview",
            &["Ctrl+/"],
            &["Cmd+/"],
        );
        assert_shortcut_action(
            &catalog,
            ShortcutCategory::View,
            "Sidebar",
            &["Ctrl+Shift+B"],
            &["Cmd+Shift+B"],
        );
        assert_shortcut_action(
            &catalog,
            ShortcutCategory::View,
            "Preferences",
            &["Ctrl+,"],
            &["Cmd+,"],
        );
        assert_shortcut_action(
            &catalog,
            ShortcutCategory::Export,
            "DOCX",
            &["Ctrl+Shift+D"],
            &["Cmd+Shift+D"],
        );
    }

    #[test]
    fn shortcut_catalog_translates_category_and_action_labels() {
        let expectations = [
            (Language::En, "Files", "Save"),
            (Language::ZhHans, "文件", "保存"),
            (Language::ZhHant, "檔案", "儲存"),
            (Language::Ja, "ファイル", "保存"),
            (Language::Fr, "Fichiers", "Enregistrer"),
            (Language::De, "Dateien", "Speichern"),
            (Language::Es, "Archivos", "Guardar"),
        ];
        for (language, category_label, save_label) in expectations {
            let catalog = shortcut_catalog(language, 3);
            let files = catalog.section(ShortcutCategory::Files).unwrap();
            assert_eq!(files.label, category_label);
            assert!(
                files
                    .actions
                    .iter()
                    .any(|action| action.label == save_label)
            );
        }
    }

    #[test]
    fn extended_heading_depth_adds_h6_shortcuts() {
        let standard = shortcut_catalog(Language::En, 5);
        let extended = shortcut_catalog(Language::En, 6);
        let standard_headings = standard.section(ShortcutCategory::Editing).unwrap().actions[5];
        let extended_headings = extended.section(ShortcutCategory::Editing).unwrap().actions[5];
        assert_eq!(
            standard_headings
                .combinations(ShortcutPlatform::WindowsLinux)
                .len(),
            6
        );
        assert_eq!(
            standard_headings
                .combinations(ShortcutPlatform::WindowsLinux)
                .first(),
            Some(&"Ctrl+0")
        );
        assert_eq!(
            extended_headings
                .combinations(ShortcutPlatform::WindowsLinux)
                .last(),
            Some(&"Ctrl+6")
        );
        assert_eq!(
            extended_headings
                .combinations(ShortcutPlatform::MacOS)
                .last(),
            Some(&"Cmd+6")
        );
    }

    #[test]
    fn substitute_replaces_positional_placeholders() {
        assert_eq!(substitute("{0} matches", &["12"]), "12 matches");
        assert_eq!(substitute("Match {0} of {1}", &["3", "9"]), "Match 3 of 9");
        // No placeholders → no allocation surprises.
        assert_eq!(substitute("plain", &[]), "plain");
        // Out-of-range index keeps the token verbatim.
        assert_eq!(substitute("{0} and {2}", &["a"]), "a and {2}");
    }

    #[test]
    fn tf_uses_template_per_language() {
        assert_eq!(tf(Language::En, Msg::StatusMatches, &["5"]), "5 matches");
        assert_eq!(
            tf(Language::ZhHans, Msg::StatusMatches, &["5"]),
            "找到 5 个匹配"
        );
        assert_eq!(
            tf(Language::ZhHant, Msg::StatusMatches, &["5"]),
            "找到 5 個符合項目"
        );
    }

    #[test]
    fn open_folder_chrome_is_localized() {
        assert_eq!(t(Language::En, Msg::ItemOpenFolder), "Open Folder");
        assert_eq!(t(Language::ZhHans, Msg::ItemOpenFolder), "打开文件夹");
        assert_eq!(t(Language::ZhHant, Msg::ItemOpenFolder), "開啟資料夾");
        assert_eq!(t(Language::Ja, Msg::PromptOpenFolder), "フォルダーを開く");
        assert_eq!(
            t(Language::Fr, Msg::StatusOpeningFolder),
            "Ouverture du dossier..."
        );
        assert_eq!(
            tf(Language::De, Msg::StatusOpenedFolder, &["C:\\Notes"]),
            "Ordner geöffnet: C:\\Notes"
        );
        assert_eq!(
            tf(Language::Es, Msg::StatusOpenFolderFailed, &["denegado"]),
            "Error al abrir la carpeta: denegado"
        );
    }

    #[test]
    fn yaml_header_label_is_localized() {
        assert_eq!(t(Language::En, Msg::LabelYaml), "YAML");
        assert_eq!(t(Language::ZhHans, Msg::LabelYaml), "YAML 头");
        assert_eq!(t(Language::ZhHant, Msg::LabelYaml), "YAML 頭");
        assert_eq!(t(Language::Ja, Msg::LabelYaml), "YAML");
        assert_eq!(t(Language::Fr, Msg::LabelYaml), "YAML");
        assert_eq!(t(Language::De, Msg::LabelYaml), "YAML");
        assert_eq!(t(Language::Es, Msg::LabelYaml), "YAML");
    }

    #[test]
    fn every_message_returns_non_empty_text_for_every_language() {
        // Exhaustiveness guard: if a new Msg variant is added without a
        // translation arm, this still compiles (the match is total) but a
        // missing arm would be a compile error. Here we sanity-check that no
        // variant accidentally maps to an empty string.
        let all = [
            Msg::MenuFile,
            Msg::MenuEdit,
            Msg::MenuView,
            Msg::MenuParagraph,
            Msg::CompactApplicationMenu,
            Msg::CompactAllMenus,
            Msg::PrefPanelCompactInterface,
            Msg::PrefPanelInterfaceZoom,
            Msg::PrefPanelCompactTranslucency,
            Msg::CompactShowSidebar,
            Msg::CompactHideSidebar,
            Msg::MenuFormat,
            Msg::MenuExport,
            Msg::MenuRepository,
            Msg::MenuHelp,
            Msg::ItemNew,
            Msg::ItemOpen,
            Msg::ItemOpenFolder,
            Msg::ItemOpenRecent,
            Msg::ItemOpenRecentEmpty,
            Msg::ItemClearRecentFiles,
            Msg::ItemSave,
            Msg::ItemSaveAs,
            Msg::ItemSaveToPath,
            Msg::MacSavePathHint,
            Msg::MacSavePathInvalid,
            Msg::ItemGitSyncSetup,
            Msg::ItemGitSyncNow,
            Msg::ItemGitResolveConflict,
            Msg::ItemNewTab,
            Msg::ItemOpenInNewTab,
            Msg::ItemCloseTab,
            Msg::ItemNextTab,
            Msg::ItemPrevTab,
            Msg::ItemExit,
            Msg::ItemUndo,
            Msg::ItemRedo,
            Msg::ItemCopy,
            Msg::ItemCut,
            Msg::ItemPaste,
            Msg::ItemPastePlain,
            Msg::ItemSelectAll,
            Msg::ItemPreviewCopyPlain,
            Msg::ItemPreviewCopyMarkdown,
            Msg::ItemPreviewCopyHtml,
            Msg::ItemPreviewSelectAll,
            Msg::ItemPreviewCopyLinkAddress,
            Msg::ItemCopyCode,
            Msg::ItemToggleView,
            Msg::ItemSourceSplitPreview,
            Msg::ItemVisualEditMode,
            Msg::ItemReadMode,
            Msg::ItemToggleSidebar,
            Msg::ItemFiles,
            Msg::ItemOutline,
            Msg::ItemFocusMode,
            Msg::ItemTypewriterMode,
            Msg::ItemCodeLineNumbers,
            Msg::ItemFind,
            Msg::ItemReplace,
            Msg::ItemFindNext,
            Msg::ItemFindPrevious,
            Msg::ItemCycleTheme,
            Msg::ItemLanguage,
            Msg::ItemBold,
            Msg::ItemItalic,
            Msg::ItemInlineCode,
            Msg::ItemStrikethrough,
            Msg::ItemUnderline,
            Msg::ItemInlineMath,
            Msg::ItemSuperscript,
            Msg::ItemSubscript,
            Msg::ItemClearFormatting,
            Msg::ShowOutlinePane,
            Msg::HideOutlinePane,
            Msg::ContextTableRow,
            Msg::ContextTableColumn,
            Msg::ItemLink,
            Msg::ItemImage,
            Msg::ItemParagraph,
            Msg::ItemH1,
            Msg::ItemH2,
            Msg::ItemH3,
            Msg::ItemH4,
            Msg::ItemH5,
            Msg::ItemH6,
            Msg::ItemBullets,
            Msg::ItemNumbers,
            Msg::ItemTask,
            Msg::ItemQuote,
            Msg::ItemCodeFence,
            Msg::ItemFormatTable,
            Msg::ItemAddTableRow,
            Msg::ItemDeleteTableRow,
            Msg::ItemMoveRowUp,
            Msg::ItemMoveRowDown,
            Msg::ItemAddTableColumn,
            Msg::ItemDeleteTableColumn,
            Msg::ItemExportMarkdown,
            Msg::ItemExportHtml,
            Msg::ItemExportPlainHtml,
            Msg::ItemExportPdf,
            Msg::ItemExportLatex,
            Msg::ItemExportDocx,
            Msg::ItemExportPng,
            Msg::ItemExportJpeg,
            Msg::ItemPreferences,
            Msg::ItemResetPreferences,
            Msg::ItemKeyboardShortcuts,
            Msg::ItemCheckForUpdates,
            Msg::ItemMarkdownReference,
            Msg::EmptyDraftPrompt,
            Msg::ItemExamplesTemplates,
            Msg::ExamplesGalleryGuides,
            Msg::ExamplesGalleryTemplates,
            Msg::ExamplesGalleryClose,
            Msg::StatusExamplesMissing,
            Msg::ItemAboutMarkion,
            Msg::LabelEditor,
            Msg::LabelPreview,
            Msg::LabelFiles,
            Msg::LabelOutline,
            Msg::LabelTable,
            Msg::LabelYaml,
            Msg::VisualTableDeleteTable,
            Msg::LabelImageAlt,
            Msg::LabelImageDestination,
            Msg::LabelImageTitle,
            Msg::SearchFind,
            Msg::SearchReplace,
            Msg::SearchPrev,
            Msg::SearchNext,
            Msg::SearchAll,
            Msg::SearchLiteral,
            Msg::SearchRegexMark,
            Msg::SearchCaseInsensitiveMark,
            Msg::SearchCaseSensitiveMark,
            Msg::SearchProgress,
            Msg::SearchClose,
            Msg::SearchMoveGrip,
            Msg::SearchMatchCase,
            Msg::SearchUseRegex,
            Msg::SearchReplaceCurrent,
            Msg::SearchReplaceAll,
            Msg::SearchUpdating,
            Msg::SearchInvalidRegex,
            Msg::SearchReadReplaceUnavailable,
            Msg::StatusCaseSensitiveFind,
            Msg::StatusCaseInsensitiveFind,
            Msg::StatusReady,
            Msg::StatusRecoveryAvailable,
            Msg::StatusRecoveredDocument,
            Msg::StatusRecoveryDiscarded,
            Msg::StatusWaitingFileTreeConfirm,
            Msg::StatusOpenCanceled,
            Msg::StatusOpenFolderCanceled,
            Msg::StatusJumpedToHeading,
            Msg::StatusNewDocument,
            Msg::StatusOpening,
            Msg::StatusImageLoading,
            Msg::StatusImageActionUnavailable,
            Msg::StatusOpeningFolder,
            Msg::StatusChoosingSaveLocation,
            Msg::MacSaveLocationHint,
            Msg::StatusEditMode,
            Msg::StatusVisualEditMode,
            Msg::StatusSplitPreviewMode,
            Msg::StatusReadMode,
            Msg::StatusSidebarShown,
            Msg::StatusSidebarHidden,
            Msg::StatusOutlineShown,
            Msg::StatusOutlineHidden,
            Msg::StatusFileTreeShown,
            Msg::StatusFileTreeHidden,
            Msg::StatusFilteringFiles,
            Msg::StatusFileTreeRefreshed,
            Msg::StatusFileTreeDuplicated,
            Msg::StatusFileTreeDuplicateFailed,
            Msg::StatusSelectTreeEntryFirst,
            Msg::StatusSaveBeforeRename,
            Msg::StatusSaveBeforeMove,
            Msg::StatusWaitingDeleteConfirm,
            Msg::StatusDeleteCanceled,
            Msg::StatusAboutMarkion,
            Msg::StatusMarkdownReference,
            Msg::StatusUpdateChecking,
            Msg::StatusUpdateUpToDate,
            Msg::StatusUpdateAvailable,
            Msg::StatusUpdateCheckFailed,
            Msg::StatusUpdateDownloading,
            Msg::StatusUpdateInstallFailed,
            Msg::StatusKeyboardShortcuts,
            Msg::StatusUndo,
            Msg::StatusNothingToUndo,
            Msg::StatusRedo,
            Msg::StatusNothingToRedo,
            Msg::StatusNoFormattingChange,
            Msg::StatusNoTableAtCursor,
            Msg::StatusTableAlreadyFormatted,
            Msg::StatusWaitingConfirm,
            Msg::StatusCanceled,
            Msg::StatusExitingMarkion,
            Msg::StatusWaitingExitConfirm,
            Msg::StatusExitCanceled,
            Msg::StatusWaitingQuitConfirm,
            Msg::StatusEditingFindQuery,
            Msg::StatusEditingReplacement,
            Msg::StatusEditing,
            Msg::StatusIndentedSelection,
            Msg::StatusOutdentedSelection,
            Msg::StatusNothingToIndent,
            Msg::StatusNothingToOutdent,
            Msg::StatusNoEdit,
            Msg::StatusClipboardEmpty,
            Msg::StatusCopiedSelection,
            Msg::StatusCopiedPreviewPlain,
            Msg::StatusCopiedPreviewMarkdown,
            Msg::StatusCopiedPreviewHtml,
            Msg::StatusCopiedLinkAddress,
            Msg::StatusCodeCopied,
            Msg::StatusPreviewSelectedAll,
            Msg::StatusNothingToCopy,
            Msg::StatusCutSelection,
            Msg::StatusNothingToCut,
            Msg::StatusComposing,
            Msg::StatusSelectedTreeEntry,
            Msg::StatusNoMatchSelected,
            Msg::StatusReplacedCurrent,
            Msg::StatusNoMatchesToReplace,
            Msg::StatusFindQueryEmpty,
            Msg::StatusNoMatches,
            Msg::StatusFmtBold,
            Msg::StatusFmtItalic,
            Msg::StatusFmtInlineCode,
            Msg::StatusFmtLink,
            Msg::StatusFmtImage,
            Msg::StatusFmtParagraph,
            Msg::StatusFmtHeading,
            Msg::StatusFmtBulletedList,
            Msg::StatusFmtNumberedList,
            Msg::StatusFmtTaskList,
            Msg::StatusFmtBlockQuote,
            Msg::StatusFmtCodeBlock,
            Msg::StatusFmtFormatTable,
            Msg::StatusFmtAddRow,
            Msg::StatusFmtDeleteRow,
            Msg::StatusFmtMoveRowUp,
            Msg::StatusFmtMoveRowDown,
            Msg::StatusFmtAddColumn,
            Msg::StatusFmtDeleteColumn,
            Msg::StatusFocusModeOn,
            Msg::StatusFocusModeOff,
            Msg::StatusTypewriterModeOn,
            Msg::StatusTypewriterModeOff,
            Msg::StatusCodeLineNumbersOn,
            Msg::StatusCodeLineNumbersOff,
            Msg::StatusRegexFind,
            Msg::StatusLiteralFind,
            Msg::StatusPreferences,
            Msg::StatusWaitingPreferenceResetConfirm,
            Msg::StatusPreferencesReset,
            Msg::StatusPreviewAdaptiveWidthOn,
            Msg::StatusPreviewAdaptiveWidthOff,
            Msg::StatusSyncScrollOn,
            Msg::StatusSyncScrollOff,
            Msg::StatusShowHiddenFilesOn,
            Msg::StatusShowHiddenFilesOff,
            Msg::StatusShowCodeFilesOn,
            Msg::StatusShowCodeFilesOff,
            Msg::StatusStableVisualInlineOn,
            Msg::StatusStableVisualInlineOff,
            Msg::StatusOpenInCurrentTabOn,
            Msg::StatusOpenInCurrentTabOff,
            Msg::StatusMarkdownAutoPairOn,
            Msg::StatusMarkdownAutoPairOff,
            Msg::StatusSilentSaveOn,
            Msg::StatusSilentSaveOff,
            Msg::StatusAutoSaveDelay,
            Msg::StatusEditorFontSize,
            Msg::StatusRenderedFontSize,
            Msg::StatusParagraphSpacing,
            Msg::StatusLineSpacing,
            Msg::StatusCodeThemeLight,
            Msg::StatusCodeThemeDark,
            Msg::StatusCodeWrapOn,
            Msg::StatusCodeWrapOff,
            Msg::StatusCodeFontSize,
            Msg::StatusCodeFontSizeFollowReading,
            Msg::StatusPreferenceResetCanceled,
            Msg::StatusLanguageSet,
            Msg::StatusRecentFilesCleared,
            Msg::StatusContextBranch,
            Msg::StatusContextCharacters,
            Msg::StatusContextWords,
            Msg::StatusContextLineColumn,
            Msg::StatusUnsupportedFile,
            Msg::StatusImageUnavailable,
            Msg::StatusRecoveryFailed,
            Msg::StatusOpened,
            Msg::StatusOpenFailed,
            Msg::StatusOpenedFolder,
            Msg::StatusWorkspaceFolderMissing,
            Msg::StatusOpenFolderFailed,
            Msg::StatusAutoSaved,
            Msg::StatusRecoverySaved,
            Msg::StatusAutoSaveFailed,
            Msg::StatusFindFailed,
            Msg::StatusPreferencesSaveFailed,
            Msg::StatusSampleThemeSaveFailed,
            Msg::StatusSaved,
            Msg::StatusSaveFailed,
            Msg::StatusGitSyncRunning,
            Msg::StatusGitSyncComplete,
            Msg::StatusGitSyncFailed,
            Msg::StatusGitSyncNotConfigured,
            Msg::StatusGitSyncConfigured,
            Msg::StatusGitIncoming,
            Msg::StatusGitAuthenticationPaused,
            Msg::StatusGitWorkspaceUpdating,
            Msg::DialogGitSyncSetupDetail,
            Msg::DialogGitConflictDetail,
            Msg::StatusSaveCanceled,
            Msg::StatusExportCanceled,
            Msg::StatusChoosingExportLocation,
            Msg::StatusExported,
            Msg::StatusExportedBuiltin,
            Msg::StatusExportedBuiltinPandocMissing,
            Msg::StatusExportedBuiltinConversionFailed,
            Msg::StatusExportBackendBuiltin,
            Msg::StatusExportBackendPandoc,
            Msg::StatusExportPandocPathReset,
            Msg::StatusExportReferenceDocSet,
            Msg::StatusExportReferenceDocReset,
            Msg::StatusExportFailed,
            Msg::StatusCreated,
            Msg::StatusCreateFileFailed,
            Msg::StatusCreateFolderFailed,
            Msg::StatusRenamedTo,
            Msg::StatusRenameFailed,
            Msg::StatusDeleted,
            Msg::StatusDeleteFailed,
            Msg::StatusShownInFileManager,
            Msg::StatusShowInFileManagerFailed,
            Msg::StatusCopiedPath,
            Msg::StatusCopiedRelativePath,
            Msg::StatusCopyPathFailed,
            Msg::StatusMovedTo,
            Msg::StatusMoveFailed,
            Msg::StatusMoveNameCollision,
            Msg::StatusMoveInvalid,
            Msg::StatusTheme,
            Msg::StatusSystemLightTheme,
            Msg::StatusSystemDarkTheme,
            Msg::StatusMatches,
            Msg::StatusReplaceFailed,
            Msg::StatusReplacedMatches,
            Msg::StatusMatchPosition,
            Msg::StatusFilesVisible,
            Msg::StatusFileMatches,
            Msg::DialogButtonOk,
            Msg::DialogButtonCancel,
            Msg::DialogButtonEnableGitSync,
            Msg::DialogButtonThisComputer,
            Msg::DialogButtonRemoteVersion,
            Msg::DialogButtonFinishMerge,
            Msg::DialogButtonFinishAndPush,
            Msg::DialogButtonAbortMerge,
            Msg::DialogButtonDiscard,
            Msg::DialogButtonDelete,
            Msg::DialogButtonReset,
            Msg::DialogButtonRestore,
            Msg::DialogButtonSave,
            Msg::DialogButtonDontSave,
            Msg::DialogButtonExitWithoutSaving,
            Msg::DialogButtonDownloadAndInstall,
            Msg::DialogButtonDownloadUpdate,
            Msg::DialogButtonDownloadManually,
            Msg::DialogButtonLater,
            Msg::DialogAboutTitle,
            Msg::DialogMarkdownReferenceTitle,
            Msg::DialogMarkdownReferenceTutorial,
            Msg::DialogAboutVersion,
            Msg::DialogAboutDescription,
            Msg::DialogAboutProjectWebsite,
            Msg::DialogAboutGithub,
            Msg::DialogAboutStarInvite,
            Msg::DialogAboutStarLink,
            Msg::DialogUpToDateTitle,
            Msg::DialogUpToDateDetail,
            Msg::DialogUpdateAvailableTitle,
            Msg::DialogUpdateAvailableDetail,
            Msg::DialogUpdateCheckFailedTitle,
            Msg::DialogUpdateCheckFailedDetail,
            Msg::DialogUpdateSaveFirstTitle,
            Msg::DialogUpdateSaveFirstDetail,
            Msg::DialogUpdateInstallFailedTitle,
            Msg::DialogUpdateInstallFailedDetail,
            Msg::DialogShortcutsTitle,
            Msg::DialogPreferencesTitle,
            Msg::DialogPreferencesDetail,
            Msg::DialogRestoreTitle,
            Msg::DialogRestoreDetail,
            Msg::DialogDiscardTitle,
            Msg::DialogDiscardNewDetail,
            Msg::DialogDiscardOpenDetail,
            Msg::DialogDiscardOpenTreeDetail,
            Msg::DialogExitTitle,
            Msg::DialogExitDetail,
            Msg::DialogCloseUnsavedTitle,
            Msg::DialogCloseUnsavedDetail,
            Msg::DialogDeleteTitle,
            Msg::DialogDeleteDetail,
            Msg::DialogDeleteFolderRecursiveTitle,
            Msg::DialogDeleteFolderRecursiveDetail,
            Msg::DialogResetTitle,
            Msg::DialogResetDetail,
            Msg::PromptOpenMarkdown,
            Msg::PromptOpenFolder,
            Msg::FileTypeMarkdown,
            Msg::FileTypeStyledHtml,
            Msg::FileTypePlainHtml,
            Msg::FileTypePdf,
            Msg::FileTypeLatex,
            Msg::FileTypeDocx,
            Msg::FileTypePng,
            Msg::FileTypeJpeg,
            Msg::ItemImportDocx,
            Msg::ItemCancelDocxImport,
            Msg::PromptImportDocx,
            Msg::ItemImportDocument,
            Msg::PromptImportDocument,
            Msg::FileTypeImportableDocument,
            Msg::StatusDocImportReading,
            Msg::StatusDocImportFailed,
            Msg::StatusDocImportEmpty,
            Msg::PromptSaveImportedMarkdown,
            Msg::StatusDocxImportReading,
            Msg::StatusDocxImportCanceled,
            Msg::StatusDocxImportFailed,
            Msg::StatusDocxImportSaving,
            Msg::StatusDocxImportSavedOpenFailed,
            Msg::StatusDocxImportSavedWithRemnants,
            Msg::StatusDocxImportDestinationOpen,
            Msg::DocxErrorRead,
            Msg::DocxErrorSourceTooLarge,
            Msg::DocxErrorMacroEnabled,
            Msg::DocxErrorEncrypted,
            Msg::DocxErrorLimitExceeded,
            Msg::DocxErrorDeadline,
            Msg::DocxErrorEmpty,
            Msg::DocxErrorInvalidDocument,
            Msg::DialogDocxImportTitle,
            Msg::DialogDocxImportSummary,
            Msg::DialogButtonSaveImport,
            Msg::DialogButtonOpenImportedDraft,
            Msg::DialogButtonContinueImport,
            Msg::DocxImportDraftTooLarge,
            Msg::DiagnosticInfo,
            Msg::DiagnosticFormattingLoss,
            Msg::DiagnosticContentLoss,
            Msg::DocxDiagLayoutNormalized,
            Msg::DocxDiagHeadingDepthReduced,
            Msg::DocxDiagNumberingNormalized,
            Msg::DocxDiagUnsafeHyperlink,
            Msg::DocxDiagMissingBookmark,
            Msg::DocxDiagMergedTableHtml,
            Msg::DocxDiagComplexTableSimplified,
            Msg::DocxDiagFloatingImageNormalized,
            Msg::DocxDiagMissingImage,
            Msg::DocxDiagUnsupportedImage,
            Msg::DocxDiagUnsupportedEquation,
            Msg::DocxDiagRevisionsAccepted,
            Msg::DocxDiagAmbiguousRevision,
            Msg::DocxDiagUnsupportedContent,
            Msg::DocxDiagExternalResourceBlocked,
            Msg::DocxDiagFieldResultPreserved,
            Msg::SummaryFilesUnit,
            Msg::SummaryMatchesUnit,
            Msg::FileTreeFilterPlaceholder,
            Msg::FileTreeFilterActive,
            Msg::FileTreeWorkspaceFallback,
            Msg::FileTreeMoreHidden,
            Msg::FileTreeEmptyState,
            Msg::FileTreeRecentWorkspaces,
            Msg::FileTreeContextOpen,
            Msg::FileTreeContextOpenInNewTab,
            Msg::FileTreeContextCreateFile,
            Msg::FileTreeContextCreateFolder,
            Msg::FileTreeContextRename,
            Msg::FileTreeContextDuplicate,
            Msg::FileTreeDuplicateMarker,
            Msg::FileTreeContextDelete,
            Msg::FileTreeContextShowInFileManager,
            Msg::FileTreeContextCopyPath,
            Msg::FileTreeContextCopyRelativePath,
            Msg::FileTreeContextRefresh,
            Msg::FileTreeContextFilterFiles,
            Msg::FileTreeNamePromptLabel,
            Msg::StatusNamingEntry,
            Msg::StatusNameRequired,
            Msg::PrefOn,
            Msg::PrefOff,
            Msg::PrefSidebarHidden,
            Msg::CustomThemeLabel,
            Msg::PrefPanelTitle,
            Msg::PrefPanelThemeSection,
            Msg::PrefPanelFollowSystemAppearance,
            Msg::PrefPanelSystemLightTheme,
            Msg::PrefPanelSystemDarkTheme,
            Msg::PrefPanelLanguageSection,
            Msg::PrefPanelOtherSection,
            Msg::PrefPanelStartupSection,
            Msg::PrefPanelStartupRestore,
            Msg::PrefPanelStartupBlank,
            Msg::PrefPanelStartupFile,
            Msg::PrefPanelStartupFolder,
            Msg::PrefPanelStartupHint,
            Msg::StatusConfiguredStartupUnavailable,
            Msg::QuickOpen,
            Msg::QuickCommands,
            Msg::QuickHeadings,
            Msg::QuickNoMatches,
            Msg::QuickPin,
            Msg::QuickUnpin,
            Msg::QuickPinned,
            Msg::RememberReading,
            Msg::ForgetReading,
            Msg::ReturnToPlace,
            Msg::LongForm,
            Msg::Measure,
            Msg::OriginalWidth,
            Msg::TryStyle,
            Msg::WritingSample,
            Msg::Immersive,
            Msg::ExitImmersive,
            Msg::FindPreference,
            Msg::NoPreference,
            Msg::PrefPanelTypographySection,
            Msg::PrefPanelAutoSaveSection,
            Msg::PrefPanelGitSection,
            Msg::PrefPanelGitBackgroundCheck,
            Msg::PrefPanelSilentSave,
            Msg::PrefPanelAutoSaveDelay,
            Msg::PrefPanelEditorFontSize,
            Msg::PrefPanelRenderedFontSize,
            Msg::PrefPanelParagraphSpacing,
            Msg::PrefPanelLineSpacing,
            Msg::PrefPanelFocusMode,
            Msg::PrefPanelTypewriterMode,
            Msg::PrefPanelCodeLineNumbers,
            Msg::PrefCompactSpacing,
            Msg::PrefVisualSourceLines,
            Msg::PrefReadOutlineFollow,
            Msg::StatusReadingUnits,
            Msg::StatusSourceCounts,
            Msg::PrefPanelCodeSection,
            Msg::PrefPanelCodeTheme,
            Msg::PrefPanelCodeThemeLight,
            Msg::PrefPanelCodeThemeDark,
            Msg::PrefPanelCodeWrap,
            Msg::PrefPanelVisualCodeFolding,
            Msg::PrefPanelCodeFontSize,
            Msg::PrefPanelCodeFontFollowReading,
            Msg::PrefPanelPreviewAdaptiveWidth,
            Msg::PrefPanelSyncScroll,
            Msg::PrefPanelShowHiddenFiles,
            Msg::PrefPanelShowCodeFiles,
            Msg::EditorPlaceholderSource,
            Msg::PrefPanelStableVisualInline,
            Msg::VisualInlineEditLink,
            Msg::VisualInlineEditFormula,
            Msg::VisualInlineFormulaLabel,
            Msg::VisualInlineEditSource,
            Msg::VisualInlineSourceLabel,
            Msg::PrefPanelOpenInCurrentTab,
            Msg::PrefPanelSingleInstance,
            Msg::PrefPanelMarkdownAutoPair,
            Msg::PrefPanelSlashCommands,
            Msg::PrefPanelSelectionToolbar,
            Msg::PrefPanelPunctuationAdjacentBold,
            Msg::PrefPanelSidebar,
            Msg::PrefPanelOutlinePosition,
            Msg::PrefPanelOutlineLeft,
            Msg::PrefPanelOutlineRight,
            Msg::PrefPanelHeadingMenu,
            Msg::PrefPanelTabGeneral,
            Msg::PrefPanelTabAppearance,
            Msg::PrefPanelTabShortcuts,
            Msg::PrefPanelTabExport,
            Msg::ShortcutCapturePrompt,
            Msg::ShortcutErrorNotAssignable,
            Msg::ShortcutErrorConflict,
            Msg::ShortcutResetAction,
            Msg::StatusShortcutUpdated,
            Msg::StatusShortcutReset,
            Msg::PrefPanelHeadingMenuThree,
            Msg::PrefPanelHeadingMenuSix,
            Msg::PrefPanelClose,
            Msg::TitleModified,
            Msg::TitleSaved,
            Msg::StatusSavedLocally,
            Msg::TooltipMinimizeWindow,
            Msg::TooltipMaximizeWindow,
            Msg::TooltipRestoreWindow,
            Msg::TooltipCloseWindow,
        ];
        for &msg in all.iter() {
            assert!(!t(Language::En, msg).is_empty(), "empty En for {msg:?}");
            assert!(
                !t(Language::ZhHans, msg).is_empty(),
                "empty ZhHans for {msg:?}"
            );
            assert!(
                !t(Language::ZhHant, msg).is_empty(),
                "empty ZhHant for {msg:?}"
            );
            assert!(!t(Language::Ja, msg).is_empty(), "empty Ja for {msg:?}");
            assert!(!t(Language::Fr, msg).is_empty(), "empty Fr for {msg:?}");
            assert!(!t(Language::De, msg).is_empty(), "empty De for {msg:?}");
            assert!(!t(Language::Es, msg).is_empty(), "empty Es for {msg:?}");
            assert_template_parity(t(Language::En, msg), t(Language::Ko, msg));
            assert!(!t(Language::Ko, msg).is_empty(), "empty Ko for {msg:?}");
        }
    }
}
mod git;
pub use git::{GitMsg, git_t, git_tf};
