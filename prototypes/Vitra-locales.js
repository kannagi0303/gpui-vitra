// English source strings are the keys. Columns: Traditional Chinese, Japanese, Korean.
const vitraLocale = (() => {
 const messages = {
  "Auto": ["自動","自動","자동"],
  "Language": ["語系","言語","언어"],
  "About Vitra": ["關於 Vitra","Vitra について","Vitra 정보"],
  "Apps": ["應用程式","アプリ","앱"],
  "Buttons": ["按鈕","ボタン","버튼"],
  "Selection": ["選取","選択","선택"],
  "Fields": ["輸入欄位","入力欄","입력란"],
  "Materials": ["材質","素材","재질"],
  "Windows": ["視窗","ウィンドウ","창"],
  "Lens": ["透鏡","レンズ","렌즈"],
  "About": ["關於","概要","정보"],
  "Glass, light and motion for GPUI.": ["探索 GPUI 的玻璃、光影與動態效果。","GPUI のガラス、光、動きを体験。","GPUI의 유리, 빛, 움직임을 만나 보세요."],
  "Open an app to start exploring.": ["開啟應用程式，開始體驗。","アプリを開いてみましょう。","앱을 열어 시작하세요."],
  "Motion study": ["動態設計原型","モーション試作","모션 프로토타입"],
  "MIT License": ["MIT 授權條款","MIT ライセンス","MIT 라이선스"],
  "This interactive prototype uses HTML, CSS, SVG and Canvas.": ["這個互動原型使用 HTML、CSS、SVG 與 Canvas。","この試作には HTML、CSS、SVG、Canvas を使用しています。","이 프로토타입은 HTML, CSS, SVG, Canvas로 제작했습니다."],
  "It explores the design of Vitra components for GPUI.": ["用於探索 GPUI 的 Vitra 元件設計。","GPUI 向けの Vitra コンポーネントのデザインを検討しています。","GPUI용 Vitra 구성 요소의 디자인을 살펴보세요."],
  "View on GitHub": ["在 GitHub 上查看","GitHub で見る","GitHub에서 보기"],
  "Interactive preview": ["互動預覽","操作プレビュー","대화형 미리 보기"],
  "Toggle theme · T": ["切換主題 · T","テーマ切替 · T","테마 전환 · T"],
  "Glass · Switch to Flat": ["玻璃 · 切換為平面","ガラス · フラットに切替","유리 · 평면으로 전환"],
  "Flat · Switch to Glass": ["平面 · 切換為玻璃","フラット · ガラスに切替","평면 · 유리로 전환"],
  "Window material and desktop hints": ["視窗材質與桌面提示","ウィンドウの素材とヒント","창 재질 및 바탕 화면 도움말"],
  "Choose accent": ["選擇強調色","アクセントカラーを選択","강조색 선택"],
  "Accent color": ["強調色","アクセントカラー","강조색"],
  "Custom color": ["自訂顏色","カスタムカラー","사용자 지정 색상"],
  "Blue": ["藍色","青","파랑"],
  "Violet": ["紫色","紫","보라"],
  "Rose": ["玫瑰色","ローズ","장미색"],
  "Orange": ["橙色","オレンジ","주황"],
  "Teal": ["藍綠色","青緑","청록"],
  "Sky": ["天藍色","空色","하늘색"],
  "Indigo": ["靛色","藍色","남색"],
  "Red": ["紅色","赤","빨강"],
  "Green": ["綠色","緑","초록"],
  "Slate": ["灰藍色","スレート","회청색"],
  "Window material": ["視窗材質","ウィンドウの素材","창 재질"],
  "Panel": ["面板","パネル","패널"],
  "Crystal": ["水晶","クリスタル","크리스털"],
  "Frost": ["霧面","すりガラス","무광"],
  "Dusk": ["暮色","夕暮れ","황혼"],
  "Backdrop blur": ["背景模糊","背景のぼかし","배경 흐림"],
  "Fill opacity": ["填色不透明度","塗りの不透明度","채우기 불투명도"],
  "Tint strength": ["染色強度","色合いの強さ","색조 강도"],
  "Applies to all apps": ["套用至所有應用程式","全アプリに適用","모든 앱에 적용"],
  "Show desktop hints": ["顯示桌面提示","デスクトップのヒントを表示","바탕 화면 도움말 표시"],
  "Reset": ["重設","リセット","초기화"],
  "Minimize": ["最小化","最小化","최소화"],
  "Maximize": ["最大化","最大化","최대화"],
  "Maximize / Restore": ["最大化 / 還原","最大化 / 元に戻す","최대화 / 복원"],
  "Close": ["關閉","閉じる","닫기"],
  "Appearance": ["外觀","外観","모양"],
  "Primary": ["主要","メイン","기본"],
  "Secondary": ["次要","サブ","보조"],
  "Toggle": ["開關","切替","전환"],
  "Enabled": ["啟用","有効","사용"],
  "Intensity": ["強度","強さ","강도"],
  "Actions": ["操作","操作","작업"],
  "Cancel": ["取消","キャンセル","취소"],
  "Apply": ["套用","適用","적용"],
  "Aura Light": ["環境光暈","光彩","주변광"],
  "Aura Light on": ["環境光暈已開啟","光彩オン","주변광 켜짐"],
  "Aura Light off": ["環境光暈已關閉","光彩オフ","주변광 꺼짐"],
  "Notifications": ["通知","通知","알림"],
  "Size": ["尺寸","サイズ","크기"],
  "Medium": ["中","中","중간"],
  "Small": ["小","小","작게"],
  "Large": ["大","大","크게"],
  "Name": ["名稱","名前","이름"],
  "Opacity": ["不透明度","不透明度","불투명도"],
  "Progress": ["進度","進捗","진행률"],
  "Preview": ["預覽","プレビュー","미리 보기"],
  "Window": ["視窗","ウィンドウ","창"],
  "Glass / Flat": ["玻璃 / 平面","ガラス / フラット","유리 / 평면"],
  "Animation": ["動畫","アニメーション","애니메이션"],
  "Replay": ["重播","再生","다시 재생"],
  "Motion controls": ["動畫控制","モーション設定","모션 설정"],
  "Transition": ["轉場","切替効果","전환 효과"],
  "Glass Wave": ["玻璃光波","ガラスの波","유리 물결"],
  "Liquid Morph": ["液態融合","液体変形","액체 변형"],
  "Organic Dissolve": ["自然侵蝕","自然な溶解","자연스러운 분해"],
  "Radial Reveal": ["圓形擴散","円形に展開","원형 확산"],
  "Light Sweep": ["光帶掃過","光の走査","빛의 흐름"],
  "Ink Spread": ["墨水暈染","インクのにじみ","잉크 번짐"],
  "Pixel Dissolve": ["像素侵蝕","ピクセル分解","픽셀 분해"],
  "Aurora": ["極光","オーロラ","오로라"],
  "Soft Fade": ["柔和淡化","フェード","부드러운 페이드"],
  "Playback": ["播放方式","再生方式","재생 방식"],
  "Full Screen": ["全螢幕","全画面","전체 화면"],
  "Simultaneous": ["同步","同時","동시"],
  "Cascade": ["分層依序","順次","순차"],
  "Ripple": ["漣漪","波紋","잔물결"],
  "Open": ["開啟","起動","열기"],
  "Opening": ["開啟動畫","起動時","열기 효과"],
  "Opening animation": ["開啟動畫","起動アニメーション","열기 애니메이션"],
  "Light Trail": ["光跡","光の軌跡","빛의 궤적"],
  "Spring Flip": ["彈性翻轉","弾む回転","탄성 회전"],
  "Replay opening · R": ["重播開啟動畫 · R","起動を再生 · R","열기 효과 재생 · R"],
  "Light / Dark · T": ["淺色 / 深色 · T","ライト / ダーク · T","밝게 / 어둡게 · T"],
  "Flat / Glass · G": ["平面 / 玻璃 · G","フラット / ガラス · G","평면 / 유리 · G"],
  "Theme": ["主題","テーマ","테마"],
  "Surface": ["材質","質感","재질"],
  "Organic": ["自然變化","ゆらぎ","변주"],
  "Vary the wave, timing and light on every switch": ["每次切換時改變波形、節奏與光線","切替ごとに波形、タイミング、光を変化","전환할 때마다 파형, 타이밍, 빛 변경"],
  "Slow ×¼": ["慢放 ×¼","低速 ×¼","저속 ×¼"],
  "Glass": ["玻璃","ガラス","유리"],
  "Flat": ["平面","フラット","평면"],
  "Light": ["淺色","ライト","밝게"],
  "Dark": ["深色","ダーク","어둡게"],
  "Accent": ["強調色","アクセント","강조색"],
  "Reduced motion": ["減少動態效果","動きを抑える","동작 줄이기"],
  "Lens Inspector": ["透鏡設定","レンズ設定","렌즈 설정"],
  "New lens": ["新增透鏡","レンズを追加","렌즈 추가"],
  "+ New": ["＋ 新增","＋ 追加","＋ 추가"],
  "Hide inspector": ["隱藏設定","設定を隠す","설정 숨기기"],
  "Active lens": ["作用中透鏡","選択中のレンズ","활성 렌즈"],
  "Freeze": ["凍結","固定","고정"],
  "Unfreeze": ["解除凍結","固定解除","고정 해제"],
  "Remove": ["移除","削除","제거"],
  "Lens shape": ["透鏡形狀","レンズの形状","렌즈 모양"],
  "Rounded": ["圓角矩形","角丸","둥근 사각형"],
  "Circle": ["圓形","円形","원형"],
  "Capsule": ["膠囊形","カプセル","캡슐"],
  "Magnifier": ["放大鏡","拡大鏡","돋보기"],
  "Optics": ["光學","光学","광학"],
  "Geometry": ["形狀","形状","모양"],
  "Material": ["材質","素材","재질"],
  "Lighting": ["光照","照明","조명"],
  "Refraction": ["折射","屈折","굴절"],
  "Zoom": ["放大倍率","倍率","배율"],
  "Edge width": ["邊緣寬度","縁の幅","가장자리 너비"],
  "Thickness": ["厚度","厚み","두께"],
  "Corner radius": ["圓角半徑","角の丸み","모서리 반경"],
  "Rim stroke": ["外框線寬","輪郭の太さ","테두리 두께"],
  "Highlight": ["高光","ハイライト","하이라이트"],
  "Light angle": ["光線角度","光の角度","빛의 각도"],
  "Accent tint": ["強調色染色","アクセントの濃さ","강조색 농도"],
  "Width": ["寬度","幅","너비"],
  "Height": ["高度","高さ","높이"],
  "Saturation": ["飽和度","彩度","채도"],
  "Edge shadow": ["邊緣陰影","縁の影","가장자리 그림자"],
  "Light intensity": ["光照強度","光の強さ","빛의 강도"],
  "Proximity light": ["感應光效","近接ライト","근접 조명"],
  "All glass": ["所有玻璃元件","全ガラス要素","모든 유리 요소"],
  "Light on": ["光效開啟","点灯","조명 켜짐"],
  "Light off": ["光效關閉","消灯","조명 꺼짐"],
  "Color": ["顏色","色","색상"],
  "Radius": ["半徑","半径","반경"],
  "Falloff": ["衰減","減衰","감쇠"],
  "Smoothing": ["平滑度","滑らかさ","부드러움"],
  "Response": ["反應時間","応答時間","응답 시간"],
  "Optical chart": ["光學圖卡","光学チャート","광학 차트"],
  "Reset lens": ["重設透鏡","レンズをリセット","렌즈 초기화"],
  "OPTICAL STUDY": ["光學研究","光学研究","광학 연구"],
  "GLASS      +      LIGHT": ["玻璃      +      光","ガラス      +      光","유리      +      빛"],
  "Drag a lens anywhere. Double-click to edit. Press L to show or hide this panel.": ["可自由拖曳透鏡，按兩下編輯。按 L 顯示或隱藏面板。","レンズをドラッグし、ダブルクリックで編集。L キーでパネルを表示・非表示。","렌즈를 끌어 이동하고 두 번 클릭해 편집하세요. L 키로 패널을 표시하거나 숨깁니다."],
  "Frozen · Click or drag through this lens.": ["已凍結 · 可穿透透鏡點擊或拖曳。","固定中 · レンズ越しにクリックやドラッグができます。","고정됨 · 렌즈 아래를 클릭하거나 드래그할 수 있습니다."],
  "Drag on the desktop or use arrow keys.": ["在桌面拖曳或使用方向鍵。","ドラッグまたは矢印キーで移動。","바탕 화면에서 끌거나 방향키로 이동하세요."],
  "Move the lens by dragging or using arrow keys": ["拖曳或使用方向鍵移動透鏡","ドラッグまたは矢印キーでレンズを移動","드래그하거나 방향키로 렌즈 이동"],
  "Drag the glass frame or use the arrow keys.": ["拖曳玻璃框或使用方向鍵。","ガラス枠をドラッグするか矢印キーで移動します。","유리 프레임을 끌거나 방향키를 사용하세요."],
  "Desktop hints are on.": ["已開啟桌面提示。","ヒントを有効にしました。","바탕 화면 도움말을 켰습니다."],
  "Try a button, then switch between Glass and Flat.": ["試試按鈕，再切換玻璃與平面材質。","ボタンを試してからガラスとフラットを切り替えましょう。","버튼을 누른 다음 유리와 평면을 전환해 보세요."],
  "Toggle Aura Light to see the desktop glow change.": ["切換環境光暈，觀察桌面光影變化。","光彩を切り替えてデスクトップの変化を確認しましょう。","주변광을 전환해 바탕 화면의 변화를 확인하세요."],
  "Drag the slider to update the progress bar.": ["拖曳滑桿來調整進度。","スライダーで進捗を変更できます。","슬라이더를 끌어 진행률을 바꿔 보세요."],
  "Choose a material to change all open windows.": ["選擇材質，套用至所有已開啟的視窗。","素材を選ぶと開いている全ウィンドウに適用されます。","재질을 선택하면 열린 창 전체에 적용됩니다."],
  "Open another app and drag the title bars to overlap the windows.": ["開啟另一個應用程式，拖曳標題列讓視窗重疊。","別のアプリを開き、タイトルバーをドラッグして重ねてみましょう。","다른 앱을 열고 제목 표시줄을 끌어 창을 겹쳐 보세요."],
  "Drag the lens across the chart or use the arrow keys.": ["在圖卡上拖曳透鏡或使用方向鍵。","チャート上でレンズをドラッグするか矢印キーで移動します。","차트에서 렌즈를 끌거나 방향키를 사용하세요."],
  "Open the project on GitHub or read the MIT License.": ["前往 GitHub 查看專案或閱讀 MIT 授權條款。","GitHub でプロジェクトや MIT ライセンスを確認できます。","GitHub에서 프로젝트나 MIT 라이선스를 확인하세요."],
  "Switch to Glass to see through the window.": ["切換為玻璃，透過視窗查看背景。","ガラスに切り替えると背景が透けて見えます。","유리로 전환하면 창 너머가 보입니다."],
  "Move the window over text or colored bars to see the edges bend the background.": ["將視窗移到文字或色條上，觀察邊緣折射。","文字や色の帯にウィンドウを重ねて縁の屈折を確認しましょう。","글자나 색상 막대 위로 창을 옮겨 가장자리 굴절을 살펴보세요."],
  "Each transition varies slightly.": ["每次轉場都略有不同。","切替ごとに少し変化します。","전환할 때마다 조금씩 달라집니다."],
  "Organic off": ["關閉自然變化","ゆらぎオフ","변주 꺼짐"],
  "Transitions follow a fixed pattern.": ["轉場使用固定模式。","一定のパターンで切り替わります。","일정한 패턴으로 전환됩니다."],
  "Background, windows and toolbars change in sequence.": ["背景、視窗和工具列依序切換。","背景、ウィンドウ、ツールバーの順に変化します。","배경, 창, 도구 모음 순으로 바뀝니다."],
  "Applied to all windows. Drag one over the colored bars.": ["已套用至所有視窗。試著拖曳視窗到色條上。","全ウィンドウに適用しました。色の帯に重ねてみましょう。","전체 창에 적용했습니다. 색상 막대 위로 창을 끌어 보세요."],
  "Slow motion": ["慢速播放","スロー再生","느린 재생"],
  "Animations play at quarter speed.": ["動畫以四分之一速度播放。","アニメーションを ¼ 倍速で再生します。","애니메이션을 ¼ 배속으로 재생합니다."],
  "Normal speed restored.": ["已恢復正常速度。","通常速度に戻りました。","기본 속도로 돌아왔습니다."],
  "Drag over icons or text. Double-click the lens to edit it.": ["拖曳到圖示或文字上，按兩下透鏡即可編輯。","アイコンや文字に重ね、ダブルクリックで編集できます。","아이콘이나 글자 위로 끌고 렌즈를 두 번 클릭해 편집하세요."],
  "Frozen": ["已凍結","固定中","고정됨"],
  "Click through the lens to use controls underneath.": ["點擊透鏡下方的控制項即可操作。","レンズの下の項目を操作できます。","렌즈 아래의 컨트롤을 클릭해 사용할 수 있습니다."],
  "Lens unlocked": ["透鏡已解鎖","固定解除","렌즈 고정 해제됨"],
  "Drag to move it.": ["拖曳即可移動。","ドラッグで移動できます。","끌어서 이동하세요."]
 }
 const languages = ['zh-Hant','ja','ko']
 const originals = new WeakMap()
 let column = -1
 function select(value){
  const preferred = navigator.languages?.length ? navigator.languages : [navigator.language]
  const language = value==='auto'
   ? preferred.map(code=>code.toLowerCase().split('-')[0]).find(code=>['en','zh','ja','ko'].includes(code))
   : value
  column = languages.indexOf(language==='zh'?'zh-Hant':language)
  document.documentElement.lang = languages[column] || 'en'
 }
 function translate(text){
  if(column<0)return text
  return text.split(/( · | — |\s+\/\s+)/).map(part=>{
   const key=part.trim()
   if(!key)return part
   const translated=messages[key]?.[column]
   if(translated)return part.replace(key,translated)
   return part.replace(/^Lens (?=\d+$)/,messages.Lens[column]+' ')
  }).join('')
 }
 function label(text){
  const key=text.trim()
  const exact=messages[key]?.[column]
  return exact ? text.replace(key,exact) : translate(text)
 }
 // Retain each original string so switching back never translates a translation.
 // Only update text nodes and labels. Leave input values, focus and events intact.
 function localize(root){
  if(!root || root.matches('script,style,svg,template,output,time,#previous,[translate="no"]'))return
  if(root.tagName==='OPTION'&&!root.hasAttribute('value'))root.value=root.textContent
  for(const attr of ['aria-label','title']){
   if(!root.hasAttribute(attr))continue
   const labels=originals.get(root)||{}
   const current=root.getAttribute(attr)
   if(current!==labels[attr]?.display){
    labels[attr]={source:current}
    originals.set(root,labels)
   }
   const item=labels[attr]
   item.display=label(item.source)
   if(current!==item.display)root.setAttribute(attr,item.display)
  }
  for(const child of root.childNodes){
   if(child.nodeType===Node.ELEMENT_NODE)localize(child)
   else if(child.nodeType===Node.TEXT_NODE && child.data.trim()){
    if(!originals.has(child))originals.set(child,child.data)
    const next=label(originals.get(child))
    if(child.data!==next)child.data=next
   }
  }
 }
 return {select,localize,label}
})()
