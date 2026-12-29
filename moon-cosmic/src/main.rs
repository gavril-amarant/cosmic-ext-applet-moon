mod moon_applet;
mod view;

use cosmic::app::Core;
use cosmic::iced::{Alignment, Length};
use cosmic::{Action, Element, Task};

fn is_cosmic_desktop() -> bool {
    let current = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let session = std::env::var("XDG_SESSION_DESKTOP").unwrap_or_default();
    let in_panel = std::env::var("COSMIC_PANEL_SIZE").is_ok();

    in_panel
        || current.to_uppercase().contains("COSMIC")
        || session.to_uppercase().contains("COSMIC")
}

fn main() -> cosmic::iced::Result {
    if is_cosmic_desktop() {
        cosmic::applet::run::<moon_applet::MoonApplet>(())
    } else {
        let settings = cosmic::app::Settings::default()
            .size(cosmic::iced::Size::new(420.0, 160.0))
            .resizable(None);
        cosmic::app::run::<UnsupportedDeDialog>(settings, ())
    }
}

// ── Fallback Error Dialog ────────────────────────────────────

struct UnsupportedDeDialog {
    core: Core,
}

#[derive(Debug, Clone)]
enum DialogMsg {
    Close,
}

impl cosmic::Application for UnsupportedDeDialog {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = DialogMsg;

    const APP_ID: &'static str = "io.github.youruser.MoonAppletError";

    fn core(&self) -> &Core { &self.core }
    fn core_mut(&mut self) -> &mut Core { &mut self.core }

    fn init(core: Core, _flags: ()) -> (Self, Task<Action<DialogMsg>>) {
        (Self { core }, Task::none())
    }

    fn view(&self) -> Element<'_, DialogMsg> {
        let content = cosmic::widget::column![
            cosmic::widget::text::title4("Unsupported Desktop Environment"),
            cosmic::widget::text(
                "This applet works only for the COSMIC desktop environment."
            ),
            cosmic::widget::row![
                cosmic::widget::Space::new().width(Length::Fill),
                cosmic::widget::button::suggested("OK")
                    .on_press(DialogMsg::Close),
            ]
        ]
        .spacing(12)
        .padding(16)
        .align_x(Alignment::Start);

        content.into()
    }

    fn update(&mut self, message: DialogMsg) -> Task<Action<DialogMsg>> {
        match message {
            DialogMsg::Close => std::process::exit(0),
        }
    }
}
