use cosmic::iced::widget::image::Handle;
use moon_core::astronomy::{LunationDayInfo, MoonInfo};
use moon_core::utils::{APP_HOMEPAGE, APP_VERSION, format_age, format_in_tz};
use crate::moon_applet::Msg;
use moon_core::location_utils::CityEntry;
use cosmic::iced::widget::scrollable::{Direction, Scrollbar};
use crate::moon_applet::lunation_scroll_id;


// ── Reusable widgets ─────────────────────────────────────────

fn field_row<'a>(label: &'a str, value: String, width: f32) -> cosmic::Element<'a, Msg> {
    cosmic::widget::row![
        cosmic::widget::text(label)
            .width(cosmic::iced::Length::Fixed(width))
            .size(10.0),
        cosmic::widget::text(value).size(10.0),
    ]
    .spacing(8)
    .into()
}

// ── Panel (icon in the bar) ──────────────────────────────────

pub fn view_panel(icon: &Handle) -> cosmic::Element<'_, Msg> {
    let row: cosmic::Element<'_, Msg> =
        cosmic::widget::row![cosmic::widget::image(icon.clone()).width(24).height(24),]
            .spacing(6)
            .align_y(cosmic::iced::Alignment::Center)
            .into();

    cosmic::widget::button::custom(row)
        .class(cosmic::theme::Button::AppletIcon)
        .on_press(Msg::TogglePopup)
        .into()
}

// ── Popup ────────────────────────────────────────────────────

fn build_event_rows<'a>(
    info: &'a MoonInfo,
    all_icons: &'a [Handle],
) -> Vec<cosmic::Element<'a, Msg>> {
    let c = &info.calendar;
    let now_jd = c.julian_date;

    // Tuple: (icon_idx, label, jd, utc_str)
    // Indices: 0 -> moon-1-NM, 14 -> moon-15-FM, 7 -> moon-8-FQ, 21 -> moon-22-LQ
    let mut events: Vec<(usize, &str, f64, &str)> = vec![
        (0, "Next New Moon:", c.next_new_moon, &c.next_new_moon_utc),
        (14, "Next Full Moon:", c.full_moon, &c.full_moon_utc),
        (7, "Next Half Moon (first):", c.first_quarter, &c.first_quarter_utc),
        (21, "Next Half Moon (last):", c.last_quarter, &c.last_quarter_utc),
    ];

    events.retain(|(_, _, jd, _)| *jd > now_jd);
    events.sort_by(|a, b| a.2.total_cmp(&b.2));

    events
        .iter()
        .map(|(icon_idx, label, _, dt)| {
            cosmic::widget::row![
                cosmic::widget::text(*label)
                    .width(cosmic::iced::Length::Fixed(113.0))
                    .size(10.0),
                cosmic::widget::row![
                    cosmic::widget::image(all_icons[*icon_idx].clone())
                        .width(12)
                        .height(12),
                    cosmic::widget::text(format_in_tz(dt, &info.tz_name)).size(10.0),
                ]
                .spacing(4)
                .align_y(cosmic::iced::Alignment::Center),
            ]
            .spacing(8)
            .align_y(cosmic::iced::Alignment::Center)
            .into()
        })
        .collect()
}



fn build_city_picker<'a>(
    open: bool,
    search: &'a str,
    all_cities: &'a [CityEntry],
) -> cosmic::Element<'a, Msg> {
    if !open {
        return cosmic::iced::widget::Space::new().into();
    }

    let query = search.trim().to_lowercase();
    let mut rows: Vec<cosmic::Element<'a, Msg>> = vec![
        cosmic::widget::button::text("Auto (OS Timezone)")
            .on_press(Msg::SelectCity(None))
            .width(cosmic::iced::Length::Fill)
            .into(),
    ];

    for entry in all_cities
        .iter()
        .filter(|c| query.is_empty() || c.display_label.to_lowercase().contains(&query))
        .take(30)
    {
        rows.push(
            cosmic::widget::button::text(&entry.display_label)
                .on_press(Msg::SelectCity(Some(entry.tz_name.clone())))
                .width(cosmic::iced::Length::Fill)
                .into(),
        );
    }

    cosmic::widget::column![
        cosmic::widget::text_input("Search city or country...", search)
            .on_input(Msg::CitySearchChanged),
        cosmic::widget::scrollable(cosmic::widget::column(rows).spacing(2))
            .height(cosmic::iced::Length::Fixed(140.0)),
    ]
    .spacing(4)
    .padding([4, 0])
    .into()
}

pub fn view_popup<'a>(
    info: &'a MoonInfo,
    icon: &'a Handle,
    all_icons: &'a [Handle],
    city_picker_open: bool,
    city_search: &'a str,
    all_cities: &'a [CityEntry],
    is_manual_city: bool,
    notifications_enabled: bool,
    notify_days: u32,
    notify_hours: u32,
    strip_rel_x: f32,
    hovered_strip_idx: Option<usize>,
) -> cosmic::Element<'a, Msg> {

    let p = &info.phase;
    let c = &info.calendar;
    let event_rows = build_event_rows(info, all_icons);
    let mh = &info.moon_horizon;

    let day_options: Vec<String> = (0..=14)
        .map(|d| if d == 1 { "1 day".to_string() } else { format!("{} days", d) })
        .collect();
    let hour_options: Vec<String> = (0..=23)
        .map(|h| if h == 1 { "1 hr".to_string() } else { format!("{} hrs", h) })
        .collect();

    let growing_waxing_str = if info.growing {
        "(increasing)"
    } else {
        "(decreasing)"
    };

    let content = cosmic::iced::widget::column![
        cosmic::iced::widget::row![
            cosmic::widget::image(icon.clone()).width(150).height(150),
            cosmic::widget::divider::vertical::default(),
            cosmic::iced::widget::column![
                cosmic::widget::text(info.phase.phase.name.clone())
                    .width(cosmic::iced::Length::Fill)
                    .align_x(cosmic::iced::Alignment::Center)
                    .size(20.0),
                cosmic::widget::text(" ")
                    .width(cosmic::iced::Length::Fill)
                    .align_x(cosmic::iced::Alignment::Center)
                    .size(10.0),   
                cosmic::iced::widget::rule::horizontal(2),
                cosmic::widget::text(" ")
                    .width(cosmic::iced::Length::Fill)
                    .align_x(cosmic::iced::Alignment::Center)
                    .size(10.0),                  
                field_row("Illumination:", format!("{:.1}% {}", info.illumination, growing_waxing_str), 70.0),
                cosmic::widget::tooltip(
                    field_row("Moon Age:", format_age(p.age), 70.0),
                    cosmic::widget::text("Time passed since the last New Moon").size(10.0),
                    cosmic::widget::tooltip::Position::Top,
                ),                
                cosmic::widget::tooltip(
                    field_row(info.next_state, info.time_remaining.clone(), 70.0),
                    cosmic::widget::text(info.next_state_tooltip).size(10.0),
                    cosmic::widget::tooltip::Position::Top,
                )
            ]
        ]
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center),
        cosmic::iced::widget::rule::horizontal(2),
        build_lunation_strip(info.day, all_icons, &info.lunation_days, hovered_strip_idx, strip_rel_x),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::iced::widget::row![
            cosmic::iced::widget::column![
                field_row("Moonrise:",format!("{}", mh.today_moonrise), 113.0),
                field_row("Moonset:",format!("{}", mh.today_moonset), 113.0),  
                cosmic::iced::widget::rule::horizontal(1),  
                field_row("Moonrise Tomorrow:",format!("{}", mh.tomorrow_moonrise), 113.0),
                field_row("Moonset Tomorrow:",format!("{}", mh.tomorrow_moonset), 113.0), 
            ].width(150),
            cosmic::widget::divider::vertical::default(),
            cosmic::iced::widget::column![
                field_row("Sunrise:",format!("{}", mh.today_sunrise), 113.0),
                field_row("Sunset:",format!("{}", mh.today_sunset), 113.0),    
                cosmic::iced::widget::rule::horizontal(1),
                field_row("Sunrise Tomorrow:",format!("{}", mh.tomorrow_sunrise), 113.0),
                field_row("Sunset Tomorrow:",format!("{}", mh.tomorrow_sunset), 113.0), 
            ],
        ]        
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::iced::widget::column(event_rows).spacing(2),
        cosmic::iced::widget::rule::horizontal(2),
        field_row(
            "Earth-Moon Distance:",
            format!(
                "{:.1} Moons | {:.1} Earths | {:.0} km",
                &info.moons_between_moon, 
                &info.earths_between_moon,
                p.distance_to_earth_km,
            ), 113.0
        ),
        field_row(
            "Earth-Sun Distance:",
            format!(
                "{:.1} Suns | {:.1} Earths | {:.0} km",
                &info.suns_between_sun, 
                &info.earths_between_sun, p.sun_distance_to_earth_km 
            ), 113.0
        ),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::widget::row![
            cosmic::widget::text("Your Location:")
                .width(cosmic::iced::Length::Fixed(113.0))
                .size(10.0),
            cosmic::widget::text(if is_manual_city {
                mh.location_label.clone()
            } else {
                format!("{} (Auto)", mh.location_label)
            })
            // .width(cosmic::iced::Length::Fill)
            .size(10.0),
            cosmic::widget::button::custom(
                cosmic::widget::text(if city_picker_open { "(Close Location)" } else { "(Change Location)" })
                    .size(10.0)
                    .font(cosmic::font::bold())
            )
            .class(cosmic::theme::Button::Link)
            .padding(0)
            .on_press(Msg::ToggleCityPicker),
        ]
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center),
        build_city_picker(city_picker_open, city_search, all_cities),
        field_row("Local DateTime:", format_in_tz(&c.utc_datetime, &info.tz_name), 113.0),
        cosmic::iced::widget::rule::horizontal(2),
        cosmic::widget::row![
            cosmic::widget::checkbox(notifications_enabled)
                .on_toggle(Msg::ToggleNotifications).size(10),
            cosmic::widget::text(" Remind me before New/Full Moon with:")
                .size(10.0),
            cosmic::widget::dropdown(
                day_options,
                Some((notify_days as usize).min(14)),
                Msg::SelectNotifyDays,
            ).text_size(10.0),
            cosmic::widget::dropdown(
                hour_options,
                Some((notify_hours as usize).min(23)),
                Msg::SelectNotifyHours,
            ).text_size(10.0),
        ].align_y(cosmic::iced::Alignment::Center),
        cosmic::iced::widget::rule::horizontal(2),        
        cosmic::widget::row![
            cosmic::iced::widget::Space::new()
                .width(cosmic::iced::Length::Fill),
            cosmic::widget::divider::vertical::default(),
            cosmic::widget::button::link("homepage")
                .on_press(Msg::OpenUrl(APP_HOMEPAGE.to_string()))
                .padding(0)
                .font_size(8),
            cosmic::widget::divider::vertical::default(),
            cosmic::widget::text(APP_VERSION)
                .size(8.0),
        ]
        .spacing(8)
        .align_y(cosmic::iced::Alignment::Center)
    ]
    .spacing(2)
    .padding(8);

    content.into()
}

fn build_lunation_strip<'a>(
    current_day: usize,
    all_icons: &'a [Handle],
    lunation_days: &'a [LunationDayInfo],
    hovered_idx: Option<usize>,
    strip_rel_x: f32,
) -> cosmic::Element<'a, Msg> {
    let base_size = 18.0_f32;
    let active_idx = hovered_idx.unwrap_or_else(|| current_day.saturating_sub(1));

    let items: Vec<cosmic::Element<'a, Msg>> = all_icons
        .iter()
        .enumerate()
        .map(|(idx, handle)| {
            let day = idx + 1;
            let is_current = day == current_day;

            let scale = match idx.abs_diff(active_idx) {
                0 => 1.55, // ~28px
                1 => 1.27, // ~24px
                2 => 1.12, // ~20.5px
                _ => 1.0,  // 18px
            };
            let icon_size = (base_size * scale).round();

            let img = cosmic::widget::image(handle.clone())
                .width(icon_size)
                .height(icon_size);

            let cell = cosmic::widget::container(img)
                .padding(2)
                .style(move |theme: &cosmic::Theme| {
                    let mut style = cosmic::iced::widget::container::Style::default();
                    if is_current {
                        let accent = theme.cosmic().accent_color();
                        style.border = cosmic::iced::Border {
                            color: accent.into(),
                            width: 1.5,
                            radius: 4.0.into(),
                        };
                    }
                    style
                });

            let tooltip_body: cosmic::Element<'a, Msg> =
                if let Some(d_info) = lunation_days.get(idx) {
                    cosmic::widget::column![
                        cosmic::widget::text(&d_info.date_label)
                            .size(10.0)
                            .font(cosmic::font::bold()),
                        cosmic::widget::text(&d_info.phase_name).size(10.0),
                        cosmic::widget::text(format!("Illumination: {:.1}%", d_info.illumination))
                            .size(10.0),
                    ]
                    .spacing(2)
                    .into()
                } else {
                    cosmic::widget::text(format!("Day {}", day)).size(10.0).into()
                };

            let with_tooltip = cosmic::widget::tooltip(
                cell,
                tooltip_body,
                cosmic::widget::tooltip::Position::Top,
            )
            .gap(6)
            .style(|theme: &cosmic::Theme| {
                let cosmic = theme.cosmic();
                cosmic::iced::widget::container::Style {
                    background: Some(cosmic::iced::Background::Color(
                        cosmic.bg_component_color().into(),
                    )),
                    text_color: Some(cosmic.on_bg_color().into()),
                    border: cosmic::iced::Border {
                        color: cosmic.bg_divider().into(),
                        width: 1.0,
                        radius: 6.0.into(), // Adjust corner roundness (e.g., 4.0, 6.0, or cosmic.corner_radii.radius_xs.into())
                    },
                    ..Default::default()
                }
            });

            // Individual cell only needs on_enter; the outer strip handles on_exit
            cosmic::widget::mouse_area(with_tooltip)
                .on_enter(Msg::StripHoverEnter(idx))
                .into()
        })
        .collect();

    let strip_row = cosmic::iced::widget::row(items)
        .spacing(4)
        .padding([0, 8, 0, 8])
        .height(34)
        .align_y(cosmic::iced::Alignment::Center);

    let scroller = cosmic::widget::scrollable(strip_row)
        .id(lunation_scroll_id())
        .direction(Direction::Horizontal(
            Scrollbar::new().width(0).scroller_width(0),
        ))
        .on_scroll(Msg::StripScrolled)
        .width(cosmic::iced::Length::Fill);

    // Invisible left and right hover zones for smooth auto-scroll
    let can_scroll_left = strip_rel_x > 0.01;
    let can_scroll_right = strip_rel_x < 0.99;

    let left_edge: cosmic::Element<'a, Msg> = if can_scroll_left {
        cosmic::widget::mouse_area(
            cosmic::widget::Space::new()
                .width(24)
                .height(34),
        )
        .on_enter(Msg::StripEdgeEnter(crate::moon_applet::StripScrollDir::Left))
        .on_exit(Msg::StripEdgeExit)
        .into()
    } else {
        cosmic::widget::Space::new().width(0).height(34).into()
    };

    let right_edge: cosmic::Element<'a, Msg> = if can_scroll_right {
        cosmic::widget::mouse_area(
            cosmic::widget::Space::new()
                .width(24)
                .height(34),
        )
        .on_enter(Msg::StripEdgeEnter(crate::moon_applet::StripScrollDir::Right))
        .on_exit(Msg::StripEdgeExit)
        .into()
    } else {
        cosmic::widget::Space::new().width(0).height(34).into()
    };

    let edge_overlay = cosmic::iced::widget::row![
        left_edge,
        cosmic::widget::Space::new().width(cosmic::iced::Length::Fill),
        right_edge,
    ]
    .height(34)
    .width(cosmic::iced::Length::Fill);

    let stacked_strip = cosmic::iced::widget::stack![
        scroller,
        edge_overlay,
    ]
    .width(cosmic::iced::Length::Fill);

    // Outer mouse_area reliably catches cursor exit from the entire strip
    cosmic::widget::mouse_area(stacked_strip)
        .on_exit(Msg::StripLeave)
        .into()
}
