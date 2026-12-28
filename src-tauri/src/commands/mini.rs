//! Windows 迷你窗。和主窗共用同一个应用进程，业务状态由主窗通过事件同步。
use tauri::{Manager, WebviewWindow, Window, WindowEvent};

use crate::{MAIN_WINDOW_LABEL, error::ErrorPayload, locale::text};

const MINI: &str = "mini";

pub(crate) fn close_with_main(window: &Window, event: &WindowEvent) {
    // 在真正销毁时再清理，避免主窗取消关闭后丢失迷你窗。
    if window.label() == MAIN_WINDOW_LABEL
        && matches!(event, WindowEvent::Destroyed)
        && let Some(mini) = window.get_webview_window(MINI)
    {
        let _ = mini.destroy();
    }
}

fn window_error(message: &str) -> ErrorPayload {
    ErrorPayload {
        kind: "window",
        code: None,
        message: message.into(),
    }
}

// Windows WebView2 创建窗口不能在同步 IPC 回调中执行。其他平台保留同一套类型绑定。
#[tauri::command]
#[specta::specta]
pub async fn open_mini_window(window: WebviewWindow) -> Result<(), ErrorPayload> {
    if window.label() != MAIN_WINDOW_LABEL {
        return Err(window_error(text(
            "请从主窗口打开迷你窗",
            "Open the mini window from the main window.",
        )));
    }
    #[cfg(windows)]
    return desktop::open(&window)
        .await
        .map_err(|err| window_error(&err.to_string()));
    #[cfg(not(windows))]
    Err(window_error(text(
        "迷你窗仅支持 Windows",
        "The mini window is only available on Windows.",
    )))
}

#[tauri::command]
#[specta::specta]
pub async fn mini_hover(window: WebviewWindow, inside: bool) -> Result<(), ErrorPayload> {
    if window.label() != MINI {
        return Err(window_error(text(
            "仅能从迷你窗调用",
            "Only the mini window can perform this action.",
        )));
    }
    #[cfg(windows)]
    return desktop::hover(&window, inside)
        .await
        .map_err(|err| window_error(&err.to_string()));
    #[cfg(not(windows))]
    {
        let _ = inside;
        Ok(())
    }
}

#[cfg(windows)]
mod desktop {
    use super::{MAIN_WINDOW_LABEL, MINI};
    use std::time::Duration;
    use tauri::{
        Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Result, WebviewUrl,
        WebviewWindow, WebviewWindowBuilder,
    };
    use tokio::sync::{Mutex, oneshot};
    use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};

    const MIN: LogicalSize<f64> = LogicalSize::new(300., 360.);
    const HANDLE: f64 = 12.;
    const SNAP: f64 = 16.;

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Bounds {
        pos: PhysicalPosition<i32>,
        size: PhysicalSize<u32>,
    }

    #[derive(Clone, Copy)]
    struct Dock {
        full: Bounds,
        strip: Bounds,
    }

    impl Dock {
        fn event(self, docked: bool) -> serde_json::Value {
            let edge = if self.strip.pos.x == self.full.pos.x {
                "left"
            } else {
                "right"
            };
            serde_json::json!({ "docked": docked, "edge": edge })
        }
    }

    struct MiniState {
        restore: Option<Dock>,
        generation: u64,
    }

    // 一次只允许一次打开/还原/收起。等待鼠标离开时释放锁，重新进入或重开即作废。
    static STATE: Mutex<MiniState> = Mutex::const_new(MiniState {
        restore: None,
        generation: 0,
    });

    pub(super) async fn open(main: &WebviewWindow) -> Result<()> {
        let mut state = STATE.lock().await;
        state.generation += 1;
        if let Some(mini) = main.get_webview_window(MINI) {
            mini.unminimize()?;
            restore(&mini, &mut state).await?;
            mini.show()?;
            return mini.set_focus();
        }
        state.restore = None;
        let mini =
            WebviewWindowBuilder::new(main, MINI, WebviewUrl::App("index.html?mini=1".into()))
                .title("UniTieba Mini")
                .inner_size(360., 580.)
                .min_inner_size(MIN.width, MIN.height)
                .resizable(true)
                .maximizable(false)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                // 让 WebView2 将主窗拖来的帖子交给 HTML5 drop 事件。
                .disable_drag_drop_handler()
                .center()
                .build()?;
        // 启动较慢时主窗口可能已经关闭。
        if main.get_webview_window(MAIN_WINDOW_LABEL).is_none() {
            mini.destroy()?;
        }
        Ok(())
    }

    // 在窗口所属线程获取句柄并同步调整几何，避免先移动再缩放时露出中间帧。
    async fn set_docked(window: &WebviewWindow, dock: Dock, docked: bool) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        let mini = window.clone();
        window.run_on_main_thread(move || {
            let _ = tx.send(apply_dock(&mini, dock, docked));
        })?;
        rx.await.map_err(|_| tauri::Error::FailedToReceiveMessage)?
    }

    fn apply_dock(window: &WebviewWindow, dock: Dock, docked: bool) -> Result<()> {
        let bounds = if docked { dock.strip } else { dock.full };
        if docked {
            window.set_resizable(false)?;
            window.set_min_size(Some(bounds.size))?;
        }
        let hwnd = window.hwnd()?;
        // SAFETY: 在 UI 线程上即时使用 Tauri 返回的当前 HWND，不跨线程保存。
        // 窗口无边框和阴影，外框与内容区等大。SWP_NOZORDER 使第二个句柄参数被忽略。
        unsafe {
            SetWindowPos(
                hwnd,
                None,
                bounds.pos.x,
                bounds.pos.y,
                bounds.size.width as i32,
                bounds.size.height as i32,
                SWP_NOACTIVATE | SWP_NOZORDER,
            )
        }
        .map_err(std::io::Error::other)?;
        if !docked {
            window.set_min_size(Some(MIN))?;
            window.set_resizable(true)?;
        }
        // 只有未手动置顶的窗口会收起。把手临时置顶，完整展开后再取消。
        // Windows 用 HWND_NOTOPMOST 将它放在普通窗口最前，且不抢走当前应用的焦点。
        window.set_always_on_top(docked)?;
        window.emit_to(MINI, "mini-docked", dock.event(docked))
    }

    async fn restore(window: &WebviewWindow, state: &mut MiniState) -> Result<()> {
        if let Some(dock) = state.restore {
            set_docked(window, dock, false).await?;
            state.restore = None;
        }
        Ok(())
    }

    // 所有坐标都用物理像素。只在当前显示器的工作区内缩成窄条，不能把窗口推到相邻屏。
    fn docked_bounds(bounds: Bounds, work: Bounds, scale: f64) -> Option<(Bounds, Bounds)> {
        let left = work.pos.x;
        let right = left + work.size.width as i32;
        let width = bounds.size.width as i32;
        let margin = (SNAP * scale).round() as i32;
        let handle = (HANDLE * scale).round() as u32;
        let distance_left = bounds.pos.x - left;
        let distance_right = right - (bounds.pos.x + width);
        if distance_left.min(distance_right) > margin || bounds.size.width >= work.size.width {
            return None;
        }
        let at_left = distance_left <= distance_right;
        let y = bounds.pos.y.clamp(
            work.pos.y,
            work.pos.y + work.size.height.saturating_sub(bounds.size.height) as i32,
        );
        let full = Bounds {
            pos: PhysicalPosition::new(if at_left { left } else { right - width }, y),
            size: bounds.size,
        };
        // 把手仅占展开窗口可见高度的中间四分之一，保留完整的还原尺寸和位置。
        let visible_height = full.size.height.min(work.size.height);
        if visible_height == 0 {
            return None;
        }
        let strip_height = (visible_height.saturating_add(2) / 4).max(1);
        let strip_y = full.pos.y + ((visible_height - strip_height) / 2) as i32;
        let strip = Bounds {
            pos: PhysicalPosition::new(if at_left { left } else { right - handle as i32 }, strip_y),
            size: PhysicalSize::new(handle, strip_height),
        };
        Some((full, strip))
    }

    pub(super) async fn hover(window: &WebviewWindow, inside: bool) -> Result<()> {
        let generation = {
            let mut state = STATE.lock().await;
            state.generation += 1;
            if inside {
                return restore(window, &mut state).await;
            }
            state.generation
        };
        tokio::time::sleep(Duration::from_millis(250)).await;
        let mut state = STATE.lock().await;
        if generation != state.generation
            || state.restore.is_some()
            || window.is_minimized()?
            || window.is_maximized()?
            || window.is_always_on_top()?
        {
            return Ok(());
        }
        let Some(monitor) = window.current_monitor()? else {
            return Ok(());
        };
        let bounds = Bounds {
            pos: window.outer_position()?,
            size: window.outer_size()?,
        };
        // 原生拖动/缩放可能让 WebView 误报离开。鼠标仍在窗口内时不收起。
        let cursor = window.cursor_position()?;
        let x = cursor.x - f64::from(bounds.pos.x);
        let y = cursor.y - f64::from(bounds.pos.y);
        if (0.0..f64::from(bounds.size.width)).contains(&x)
            && (0.0..f64::from(bounds.size.height)).contains(&y)
        {
            return Ok(());
        }
        let area = monitor.work_area();
        let work = Bounds {
            pos: area.position,
            size: area.size,
        };
        let Some((full, strip)) = docked_bounds(bounds, work, monitor.scale_factor()) else {
            return Ok(());
        };
        let dock = Dock { full, strip };
        state.restore = Some(dock);
        let result = set_docked(window, dock, true).await;
        if result.is_err() {
            let _ = restore(window, &mut state).await;
        }
        result
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn bounds(x: i32, y: i32, width: u32, height: u32) -> Bounds {
            Bounds {
                pos: PhysicalPosition::new(x, y),
                size: PhysicalSize::new(width, height),
            }
        }

        #[test]
        fn dock_events_keep_the_same_edge_when_restoring() {
            let screen = bounds(-1920, 0, 1920, 1040);
            for (x, edge) in [(-1930, "left"), (-550, "right")] {
                let (full, strip) = docked_bounds(bounds(x, 20, 540, 870), screen, 1.5).unwrap();
                let dock = Dock { full, strip };
                for docked in [true, false] {
                    assert_eq!(
                        dock.event(docked),
                        serde_json::json!({ "docked": docked, "edge": edge })
                    );
                }
            }
        }

        #[test]
        fn dock_on_negative_monitor_with_scaled_handle() {
            let screen = bounds(-1920, 0, 1920, 1040);
            assert_eq!(
                docked_bounds(bounds(-550, 675, 540, 870), screen, 1.5),
                Some((bounds(-540, 170, 540, 870), bounds(-18, 496, 18, 218)))
            );
            assert_eq!(
                docked_bounds(bounds(-1930, -20, 500, 650), screen, 1.5),
                Some((bounds(-1920, 0, 500, 650), bounds(-1920, 243, 18, 163)))
            );
        }

        #[test]
        fn retain_user_size_and_only_dock_near_a_side() {
            let screen = bounds(40, 0, 1880, 1080);
            assert_eq!(docked_bounds(bounds(80, 0, 360, 580), screen, 1.), None);
            assert_eq!(docked_bounds(bounds(40, 0, 1880, 580), screen, 1.), None);
            assert_eq!(
                docked_bounds(bounds(51, 87, 470, 615), screen, 1.),
                Some((bounds(40, 87, 470, 615), bounds(40, 317, 12, 154)))
            );
        }

        #[test]
        fn handle_is_centered_on_the_visible_part_of_the_window() {
            let screen = bounds(0, -1080, 1920, 1040);
            let expanded = bounds(0, -1000, 360, 580);
            assert_eq!(
                docked_bounds(expanded, screen, 1.),
                Some((expanded, bounds(0, -783, 12, 145)))
            );
            let tall = bounds(1200, -1080, 720, 1160);
            assert_eq!(
                docked_bounds(tall, screen, 2.),
                Some((tall, bounds(1896, -690, 24, 260)))
            );
        }

        #[test]
        fn tiny_work_area_has_no_zero_height_handle() {
            let expanded = bounds(0, 0, 360, 580);
            assert_eq!(
                docked_bounds(expanded, bounds(0, 0, 800, 1), 1.),
                Some((expanded, bounds(0, 0, 12, 1)))
            );
            assert_eq!(docked_bounds(expanded, bounds(0, 0, 800, 0), 1.), None);
        }
    }
}
