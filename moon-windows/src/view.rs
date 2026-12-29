use crate::{Msg, StripScrollDir};
use iced::widget::image::Handle;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{
    button, checkbox, column, container, horizontal_rule, image, mouse_area, pick_list, row,
    scrollable, stack, text, text_input, tooltip, vertical_rule, Space,
};

use iced::{font, Alignment, Border, Color, Element, Length, Padding};
use moon_core::astronomy::{LunationDayInfo, MoonInfo};
use moon_core::location_utils::CityEntry;
use moon_core::utils::{format_age, format_in_tz, APP_HOMEPAGE, APP_VERSION};

pub fn lunation_scroll_id() -> scrollable::Id {
    scrollable::Id::new("lunation-strip-scroll")
}

fn field_row<'a>(label: &'a str, value: String, width: f32) -> Element<'a, Msg> {
    row![
        text(label).width(Length::Fixed(width)).size(11.0),
        text(value).size(11.0),
    ]
    .spacing(8)
    .into()
}

fn tooltip_box<'a>(content: impl Into<Element<'a, Msg>>) -> Element<'a, Msg> {
    container(content)
        .padding([4, 8])
        .style(|_theme| container::Style {
            background: Some(Color::from_rgb8(20, 20, 24).into()),
            text_color: Some(Color::from_rgb8(240, 240, 245)),
            border: Border {
                color: Color::from_rgb8(65, 65, 84),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn build_event_rows<'a>(info: &'a MoonInfo, all_icons: &'a [Handle]) -> Vec<Element<'a, Msg>> {
    let c = &info.calendar;
    let now_jd = c.julian_date;

    let mut events: Vec<(usize, &str, f64, &str)> = vec![
        (0, "Next New Moon:", c.next_new_moon, &c.next_new_moon_utc),
        (14, "Next Full Moon:", c.full_moon, &c.full_moon_utc),
        (
            7,
            "Next Half Moon (first):",
            c.first_quarter,
            &c.first_quarter_utc,
        ),
        (
            21,
            "Next Half Moon (last):",
            c.last_quarter,
            &c.last_quarter_utc,
        ),
    ];

    events.retain(|(_, _, jd, _)| *jd > now_jd);
    events.sort_by(|a, b| a.2.total_cmp(&b.2));

    events
        .iter()
        .map(|(icon_idx, label, _, dt)| {
            row![
                text(*label).width(Length::Fixed(125.0)).size(11.0),
                row![
                    image(all_icons[*icon_idx].clone()).width(13).height(13),
                    text(format_in_tz(dt, &info.tz_name)).size(11.0),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        })
        .collect()
}

fn build_city_picker<'a>(
    open: bool,
    search: &'a str,
    all_cities: &'a [CityEntry],
) -> Element<'a, Msg> {
    if !open {
        return Space::new(0, 0).into();
    }

    let query = search.trim().to_lowercase();
    let mut rows: Vec<Element<'a, Msg>> = vec![button(text("Auto (OS Timezone)").size(11.0))
        .on_press(Msg::SelectCity(None))
        .width(Length::Fill)
        .into()];

    for entry in all_cities
        .iter()
        .filter(|c| query.is_empty() || c.display_label.to_lowercase().contains(&query))
        .take(30)
    {
        rows.push(
            button(text(&entry.display_label).size(11.0))
                .on_press(Msg::SelectCity(Some(entry.tz_name.clone())))
                .width(Length::Fill)
                .into(),
        );
    }

    column![
        text_input("Search city or country...", search)
            .on_input(Msg::CitySearchChanged)
            .size(11.0),
        scrollable(column(rows).spacing(2)).height(Length::Fixed(120.0)),
    ]
    .spacing(4)
    .padding(Padding::from([4, 0]))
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
    autostart_enabled: bool,
) -> Element<'a, Msg> {
    let p = &info.phase;
    let c = &info.calendar;
    let event_rows = build_event_rows(info, all_icons);
    let mh = &info.moon_horizon;

    let day_options: Vec<u32> = (0..=14).collect();
    let hour_options: Vec<u32> = (0..=23).collect();

    let growing_waxing_str = if info.growing {
        "(increasing)"
    } else {
        "(decreasing)"
    };

    let content = column![
        row![
            image(icon.clone()).width(140).height(140),
            container(vertical_rule(1)).height(130),
            column![
                text(&info.phase.phase.name)
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .size(20.0),
                Space::new(0, 6),
                horizontal_rule(1),
                Space::new(0, 6),
                field_row(
                    "Illumination:",
                    format!("{:.1}% {}", info.illumination, growing_waxing_str),
                    80.0
                ),
                tooltip(
                    field_row("Moon Age:", format_age(p.age), 80.0),
                    tooltip_box(text("Time passed since the last New Moon").size(11.0)),
                    tooltip::Position::Top,
                ),
                tooltip(
                    field_row(info.next_state, info.time_remaining.clone(), 80.0),
                    tooltip_box(text(info.next_state_tooltip).size(11.0)),
                    tooltip::Position::Top,
                )
            ]
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        build_lunation_strip(
            info.day,
            all_icons,
            &info.lunation_days,
            hovered_strip_idx,
            strip_rel_x
        ),
        horizontal_rule(1),
        row![
            column![
                field_row("Moonrise:", mh.today_moonrise.clone(), 120.0),
                field_row("Moonset:", mh.today_moonset.clone(), 120.0),
                horizontal_rule(1),
                field_row("Moonrise Tomorrow:", mh.tomorrow_moonrise.clone(), 120.0),
                field_row("Moonset Tomorrow:", mh.tomorrow_moonset.clone(), 120.0),
            ]
            .width(Length::FillPortion(1))
            .spacing(2),
            container(vertical_rule(1)).height(78),
            column![
                field_row("Sunrise:", mh.today_sunrise.clone(), 120.0),
                field_row("Sunset:", mh.today_sunset.clone(), 120.0),
                horizontal_rule(1),
                field_row("Sunrise Tomorrow:", mh.tomorrow_sunrise.clone(), 120.0),
                field_row("Sunset Tomorrow:", mh.tomorrow_sunset.clone(), 120.0),
            ]
            .width(Length::FillPortion(1))
            .spacing(2),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        column(event_rows).spacing(2),
        horizontal_rule(1),
        field_row(
            "Earth-Moon Distance:",
            format!(
                "{:.1} Moons | {:.1} Earths | {:.0} km",
                info.moons_between_moon, info.earths_between_moon, p.distance_to_earth_km,
            ),
            125.0
        ),
        field_row(
            "Earth-Sun Distance:",
            format!(
                "{:.1} Suns | {:.1} Earths | {:.0} km",
                info.suns_between_sun, info.earths_between_sun, p.sun_distance_to_earth_km
            ),
            125.0
        ),
        horizontal_rule(1),
        row![
            text("Your Location:")
                .width(Length::Fixed(125.0))
                .size(11.0),
            text(if is_manual_city {
                mh.location_label.clone()
            } else {
                format!("{} (Auto)", mh.location_label)
            })
            .size(11.0),
            button(
                text(if city_picker_open {
                    "(Close Location)"
                } else {
                    "(Change Location)"
                })
                .size(11.0)
            )
            .style(|_theme, status| {
                let color = match status {
                    button::Status::Hovered => Color::from_rgb8(170, 210, 255),
                    button::Status::Pressed => Color::from_rgb8(100, 150, 230),
                    _ => Color::from_rgb8(130, 180, 255),
                };
                button::Style {
                    background: None,
                    text_color: color,
                    ..Default::default()
                }
            })
            .padding(0)
            .on_press(Msg::ToggleCityPicker),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        build_city_picker(city_picker_open, city_search, all_cities),
        field_row(
            "Local DateTime:",
            format_in_tz(&c.utc_datetime, &info.tz_name),
            125.0
        ),
        horizontal_rule(1),
        row![
            checkbox("", notifications_enabled)
                .on_toggle(Msg::ToggleNotifications)
                .size(14),
            text("Remind me before New/Full Moon with:").size(11.0),
            pick_list(day_options, Some(notify_days), Msg::SelectNotifyDays).text_size(11.0),
            text("days").size(11.0),
            pick_list(hour_options, Some(notify_hours), Msg::SelectNotifyHours).text_size(11.0),
            text("hrs").size(11.0),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        row![
            checkbox("", autostart_enabled)
                .on_toggle(Msg::ToggleAutostart)
                .size(14),
            text("Start automatically with Windows").size(11.0),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        row![
            Space::new(Length::Fill, 0),
            button(text("homepage").size(10.0))
                .style(button::text)
                .on_press(Msg::OpenUrl(APP_HOMEPAGE.to_string()))
                .padding(0),
            container(vertical_rule(1)).height(14),
            text(APP_VERSION).size(10.0),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
    ]
    .spacing(5)
    .padding(12);
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Color::from_rgb8(28, 28, 32).into()),
            border: Border {
                color: Color::from_rgb8(70, 70, 80),
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        })
        .into()
}
fn build_lunation_strip<'a>(
    current_day: usize,
    all_icons: &'a [Handle],
    lunation_days: &'a [LunationDayInfo],
    hovered_idx: Option<usize>,
    strip_rel_x: f32,
) -> Element<'a, Msg> {
    let base_size = 18.0_f32;
    let active_idx = hovered_idx.unwrap_or_else(|| current_day.saturating_sub(1));
    let items: Vec<Element<'a, Msg>> = all_icons
        .iter()
        .enumerate()
        .map(|(idx, handle)| {
            let day = idx + 1;
            let is_current = day == current_day;
            let scale = match idx.abs_diff(active_idx) {
                0 => 1.55,
                1 => 1.27,
                2 => 1.12,
                _ => 1.0,
            };
            let icon_size = (base_size * scale).round();
            let img = image(handle.clone()).width(icon_size).height(icon_size);
            let cell = container(img).padding(2).style(move |_theme| {
                let mut style = container::Style::default();
                if is_current {
                    style.border = Border {
                        color: Color::from_rgb8(130, 180, 255),
                        width: 1.5,
                        radius: 4.0.into(),
                    };
                }
                style
            });
            let tooltip_body: Element<'a, Msg> = if let Some(d_info) = lunation_days.get(idx) {
                column![
                    text(&d_info.date_label).size(11.0).font(font::Font {
                        weight: font::Weight::Bold,
                        ..Default::default()
                    }),
                    text(&d_info.phase_name).size(11.0),
                    text(format!("Illumination: {:.1}%", d_info.illumination)).size(11.0),
                ]
                .spacing(2)
                .into()
            } else {
                text(format!("Day {}", day)).size(11.0).into()
            };
            let with_tooltip =
                tooltip(cell, tooltip_box(tooltip_body), tooltip::Position::Top).gap(6);
            mouse_area(with_tooltip)
                .on_enter(Msg::StripHoverEnter(idx))
                .into()
        })
        .collect();
    let strip_row = row(items)
        .spacing(4)
        .padding(Padding::from([0, 8]))
        .height(34)
        .align_y(Alignment::Center);
    let scroller = scrollable(strip_row)
        .id(lunation_scroll_id())
        .direction(Direction::Horizontal(
            Scrollbar::new().width(0).scroller_width(0),
        ))
        .on_scroll(Msg::StripScrolled)
        .width(Length::Fill);
    let can_scroll_left = strip_rel_x > 0.01;
    let can_scroll_right = strip_rel_x < 0.99;
    let left_edge: Element<'a, Msg> = if can_scroll_left {
        mouse_area(Space::new(24, 34))
            .on_enter(Msg::StripEdgeEnter(StripScrollDir::Left))
            .on_exit(Msg::StripEdgeExit)
            .into()
    } else {
        Space::new(0, 34).into()
    };
    let right_edge: Element<'a, Msg> = if can_scroll_right {
        mouse_area(Space::new(24, 34))
            .on_enter(Msg::StripEdgeEnter(StripScrollDir::Right))
            .on_exit(Msg::StripEdgeExit)
            .into()
    } else {
        Space::new(0, 34).into()
    };
    let edge_overlay = row![left_edge, Space::new(Length::Fill, 0), right_edge,]
        .height(34)
        .width(Length::Fill);
    let stacked_strip = stack![scroller, edge_overlay].width(Length::Fill);
    mouse_area(stacked_strip).on_exit(Msg::StripLeave).into()
}
