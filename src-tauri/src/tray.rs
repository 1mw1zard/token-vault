use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    App, Manager, Runtime,
};

/// Mock usage stats (replace with real data later).
mod mock_usage {
    pub const TOKENS_DISPLAY: &str = "125,420";
    pub const COST: &str = "$0.45";
}

struct ModelBridgeTrayState<R: Runtime = tauri::Wry> {
    current_label: MenuItem<R>,
    gpt: CheckMenuItem<R>,
    claude: CheckMenuItem<R>,
    gemini: CheckMenuItem<R>,
    grok: CheckMenuItem<R>,
}

fn model_display_name(id: &str) -> &'static str {
    match id {
        "model_gpt4" => "GPT-4o",
        "model_claude" => "Claude 3.5 Sonnet",
        "model_gemini" => "Gemini 1.5 Pro",
        "model_grok" => "Grok-2",
        _ => "Unknown",
    }
}

fn apply_model_selection<R: Runtime>(
    state: &ModelBridgeTrayState<R>,
    id: &str,
) -> tauri::Result<()> {
    if !matches!(
        id,
        "model_gpt4" | "model_claude" | "model_gemini" | "model_grok"
    ) {
        return Ok(());
    }

    state.gpt.set_checked(id == "model_gpt4")?;
    state.claude.set_checked(id == "model_claude")?;
    state.gemini.set_checked(id == "model_gemini")?;
    state.grok.set_checked(id == "model_grok")?;

    state
        .current_label
        .set_text(format!("当前模型: {}", model_display_name(id)))?;
    Ok(())
}

fn show_main_window<R: Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn init_tray<R: Runtime>(app: &mut App<R>) -> tauri::Result<()> {
    let title = MenuItem::with_id(app, "mb_title", "🤖 ModelBridge", false, None::<&str>)?;
    let current_label = MenuItem::with_id(
        app,
        "mb_current",
        "当前模型: Claude 3.5 Sonnet",
        false,
        None::<&str>,
    )?;

    let sep1 = PredefinedMenuItem::separator(app)?;

    let m_gpt = CheckMenuItem::with_id(
        app,
        "model_gpt4",
        "GPT-4o",
        true,
        false,
        None::<&str>,
    )?;
    let m_claude = CheckMenuItem::with_id(
        app,
        "model_claude",
        "Claude 3.5 Sonnet",
        true,
        true,
        None::<&str>,
    )?;
    let m_gemini = CheckMenuItem::with_id(
        app,
        "model_gemini",
        "Gemini 1.5 Pro",
        true,
        false,
        None::<&str>,
    )?;
    let m_grok = CheckMenuItem::with_id(app, "model_grok", "Grok-2", true, false, None::<&str>)?;

    let switch_submenu = Submenu::with_items(
        app,
        "🔄 切换模型",
        true,
        &[&m_gpt, &m_claude, &m_gemini, &m_grok],
    )?;

    let sep2 = PredefinedMenuItem::separator(app)?;

    let usage_header =
        MenuItem::with_id(app, "mb_usage_hdr", "📊 今日用量", false, None::<&str>)?;
    let usage_tokens = MenuItem::with_id(
        app,
        "mb_tokens",
        &format!("   Token: {}", mock_usage::TOKENS_DISPLAY),
        false,
        None::<&str>,
    )?;
    let usage_cost = MenuItem::with_id(
        app,
        "mb_cost",
        &format!("   费用: {}", mock_usage::COST),
        false,
        None::<&str>,
    )?;

    let sep3 = PredefinedMenuItem::separator(app)?;

    let dashboard = MenuItem::with_id(app, "dashboard", "📊 打开仪表盘", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "⚙️ 设置", true, None::<&str>)?;

    let sep4 = PredefinedMenuItem::separator(app)?;

    let quit = MenuItem::with_id(app, "quit", "❌ 退出", true, None::<&str>)?;

    let tray_state = ModelBridgeTrayState {
        current_label: current_label.clone(),
        gpt: m_gpt.clone(),
        claude: m_claude.clone(),
        gemini: m_gemini.clone(),
        grok: m_grok.clone(),
    };
    app.manage(tray_state);

    let menu = Menu::with_items(
        app,
        &[
            &title,
            &current_label,
            &sep1,
            &switch_submenu,
            &sep2,
            &usage_header,
            &usage_tokens,
            &usage_cost,
            &sep3,
            &dashboard,
            &settings,
            &sep4,
            &quit,
        ],
    )?;

    let icon = app
        .default_window_icon()
        .cloned()
        .unwrap_or_else(|| Image::from_bytes(include_bytes!("../icons/32x32.png")).expect("bad icon"));

    TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .tooltip("ModelBridge")
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| {
            let id = event.id.as_ref();
            if let Some(state) = app.try_state::<ModelBridgeTrayState>() {
                if let Err(e) = apply_model_selection(&state, id) {
                    eprintln!("[tray] model selection: {e}");
                }
            }
            match id {
                "quit" => app.exit(0),
                "dashboard" | "settings" => show_main_window(&app),
                _ => {}
            }
        })
        .build(app)?;

    Ok(())
}
