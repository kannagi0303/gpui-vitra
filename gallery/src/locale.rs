use std::cell::Cell;
thread_local! {static LANGUAGE:Cell<usize>=const{Cell::new(1)};}
pub fn clock() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let now = js_sys::Date::new_0();
        format!("{:02}:{:02}", now.get_hours(), now.get_minutes())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let now =
            time::OffsetDateTime::now_local().unwrap_or_else(|_| time::OffsetDateTime::now_utc());
        format!("{:02}:{:02}", now.hour(), now.minute())
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn file() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|d| std::path::PathBuf::from(d).join("Vitra-Motion-language"))
}
#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
pub fn init() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    let saved = file().and_then(|p| std::fs::read_to_string(p).ok());
    #[cfg(target_arch = "wasm32")]
    let saved = storage().and_then(|s| s.get_item("vitra.gallery.language").ok().flatten());
    let i = saved
        .and_then(|s| s.parse().ok())
        .filter(|i| *i <= 4)
        .unwrap_or(0);
    select(i);
    i
}
pub fn save(i: usize) {
    select(i);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = file() {
        let _ = std::fs::write(p, i.to_string());
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = storage() {
        let _ = s.set_item("vitra.gallery.language", &i.to_string());
    }
}
fn select(i: usize) {
    #[cfg(not(target_arch = "wasm32"))]
    let auto = || sys_locale::get_locale().and_then(|tag| language(&tag));
    #[cfg(target_arch = "wasm32")]
    let auto = || {
        let nav = web_sys::window()?.navigator();
        nav.languages()
            .iter()
            .filter_map(|value| value.as_string())
            .find_map(|tag| language(&tag))
            .or_else(|| nav.language().and_then(|tag| language(&tag)))
    };
    LANGUAGE.set(if i == 0 { auto().unwrap_or(1) } else { i });
}
fn language(tag: &str) -> Option<usize> {
    let code = tag.split(['-', '_']).next()?;
    ["en", "zh", "ja", "ko"]
        .iter()
        .position(|v| code.eq_ignore_ascii_case(v))
        .map(|v| v + 1)
}
pub fn tr(s: &'static str) -> &'static str {
    let i = LANGUAGE.get();
    if i <= 1 {
        return s;
    }
    let text = translated(s, i);
    #[cfg(target_arch = "wasm32")]
    let text = web_label(text);
    text
}
// GPUI 0.3 canvas fallback covers Han, kana and Hangul, but skips these
// punctuation marks. Use Plex equivalents only for fixed UI labels.
#[cfg(target_arch = "wasm32")]
fn web_label(text: &'static str) -> &'static str {
    if !text.contains(['、', '，', '。', '・', 'ー', '＋']) {
        return text;
    }
    thread_local! {
        static LABELS:std::cell::RefCell<std::collections::HashMap<&'static str,&'static str>>=Default::default();
    }
    LABELS.with(|labels| {
        *labels.borrow_mut().entry(text).or_insert_with(|| {
            // One permanent string per affected entry in the compiled catalog.
            text.replace(['、', '，'], ", ")
                .replace('。', ".")
                .replace('・', "·")
                .replace('ー', "—")
                .replace('＋', "+")
                .leak()
        })
    })
}
fn translated(s: &'static str, i: usize) -> &'static str {
    if let Some(value) = crate::spec::translated(s, i - 2) {
        return value;
    }
    let variants = match s {
        "Enter #RRGGBB" => ["請輸入 #RRGGBB", " #RRGGBB を入力", " #RRGGBB 입력"],
        "Sound on" => ["音效已開啟", "効果音オン", "효과음 켜짐"],
        "Sound off" => ["音效已關閉", "効果音オフ", "효과음 꺼짐"],
        "Reset light" => ["重設光效", "ライトをリセット", "조명 초기화"],
        "Cancelled" => ["已取消", "キャンセル済み", "취소됨"],
        "Started" => ["已開始", "開始済み", "시작됨"],
        "Field action" => ["欄位操作", "入力欄の操作", "입력란 작업"],
        "Icon toggled" => ["已切換圖示", "アイコンを切り替えました", "아이콘 전환됨"],
        "Round selection changed" => [
            "已切換圓形選項",
            "丸ボタンの選択を変更しました",
            "원형 선택 변경됨",
        ],
        "Round" => ["圓形", "丸型", "원형"],
        "Toggle accent" => ["切換強調色", "アクセントカラーの切り替え", "강조색 전환"],
        "Toggle selection" => ["切換選取", "選択の切り替え", "선택 전환"],
        "Slider & progress" => ["滑桿與進度", "スライダーと進捗", "슬라이더 및 진행률"],
        "Slider" => ["滑桿", "スライダー", "슬라이더"],
        "Task state" => ["工作狀態", "処理状態", "작업 상태"],
        "Icon & round" => ["圖示與圓形", "アイコンと円形", "아이콘 및 원형"],
        "Scale" => ["縮放", "倍率", "크기"],
        "Checkbox" => ["核取方塊", "チェックボックス", "확인란"],
        "Select" => ["下拉選單", "選択リスト", "목록"],
        "Text input" => ["文字輸入", "文字入力", "텍스트 입력"],
        "Editable" => ["可編輯", "編集可能", "편집 가능"],
        "Editable text" => ["可編輯文字", "編集可能なテキスト", "편집 가능한 텍스트"],
        "Read only" => ["唯讀", "読み取り専用", "읽기 전용"],
        "Disabled" => ["停用", "無効", "사용 안 함"],
        "Ready" => ["就緒", "準備完了", "준비"],
        "Loading" => ["載入中", "読み込み中", "로드 중"],
        "Field button" => ["欄位按鈕", "入力ボタン", "입력 버튼"],
        "Compact" => ["精簡", "小型", "소형"],
        "Solid" => ["實色", "単色", "단색"],
        "Menu" => ["選單", "メニュー", "메뉴"],
        "On" => ["開", "オン", "켜짐"],
        "Off" => ["關", "オフ", "꺼짐"],
        "Checked" => ["已勾選", "選択済み", "선택됨"],
        "Unchecked" => ["未勾選", "未選択", "선택 안 됨"],
        "Material samples" => ["材質樣本", "素材サンプル", "재질 예시"],
        "Player lens" => ["播放器透鏡", "プレーヤーレンズ", "플레이어 렌즈"],
        "Flat reference · Switch to Glass to see refraction" => [
            "切換至玻璃以查看折射",
            "ガラスに切り替えて屈折を表示",
            "유리로 전환해 굴절 확인",
        ],
        "Start" => ["開始", "開始", "시작"],
        "First action" => ["第一個動作", "操作 1", "작업 1"],
        "Second action" => ["第二個動作", "操作 2", "작업 2"],
        "Control" => ["控制項", "コントロール", "컨트롤"],
        "Field" => ["欄位", "入力欄", "필드"],
        "Card" => ["卡片", "カード", "카드"],
        "Card frost" => ["霧面卡片", "すりガラスカード", "무광 카드"],
        "Inset" => ["內嵌", "埋め込み", "삽입"],
        "Popup" => ["彈出層", "ポップアップ", "팝업"],
        "Title" => ["標題列", "タイトル", "제목"],
        "Play" => ["播放", "再生", "재생"],
        "Player" => ["播放器", "プレーヤー", "플레이어"],
        "Reference" => ["原圖", "参照", "원본"],
        _ => return s,
    };
    variants[i - 2]
}
#[cfg(not(target_arch = "wasm32"))]
fn hints_path() -> Option<std::path::PathBuf> {
    file().map(|path| path.with_file_name("Vitra-Motion-hints"))
}
pub fn hints() -> bool {
    #[cfg(target_arch = "wasm32")]
    let v = storage().and_then(|s| s.get_item("vitra.motion.hints").ok().flatten());
    #[cfg(not(target_arch = "wasm32"))]
    let v = hints_path().and_then(|p| std::fs::read_to_string(p).ok());
    v.as_deref() != Some("off")
}
pub fn save_hints(enabled: bool) {
    let v = if enabled { "on" } else { "off" };
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = storage() {
        let _ = s.set_item("vitra.motion.hints", v);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(p) = hints_path() {
        let _ = std::fs::write(p, v);
    }
}
