// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, row, settings, text};
use cosmic::{Apply, Element};
use cosmic_comp_config::CosmicCompConfig;
use cosmic_comp_config::input::{AccelProfile, ClickMethod, GestureAction, ScrollMethod};
use cosmic_settings_page::{self as page, Section, section};
use slotmap::SlotMap;

use super::{Message, SwipeDirection};

pub struct Page {
    gesture_action_labels: Vec<String>,
}

/// Actions offered for each swipe, in dropdown order.
fn gesture_actions() -> [GestureAction; 7] {
    [
        GestureAction::None,
        GestureAction::PrevWorkspace,
        GestureAction::NextWorkspace,
        GestureAction::WorkspaceOverview,
        GestureAction::AppLibrary,
        GestureAction::WindowSwitcher,
        GestureAction::WindowSwitcherPrevious,
    ]
}

impl Default for Page {
    fn default() -> Self {
        Self {
            gesture_action_labels: vec![
                fl!("gesture-action", "none"),
                fl!("gesture-action", "prev-workspace"),
                fl!("gesture-action", "next-workspace"),
                fl!("gesture-action", "overview"),
                fl!("gesture-action", "app-library"),
                fl!("gesture-action", "window-switcher"),
                fl!("gesture-action", "window-switcher-previous"),
            ],
        }
    }
}

impl page::Page<crate::pages::Message> for Page {
    fn content(
        &self,
        sections: &mut SlotMap<section::Entity, Section<crate::pages::Message>>,
    ) -> Option<page::Content> {
        Some(vec![
            sections.insert(touchpad()),
            sections.insert(click_behavior()),
            sections.insert(scrolling()),
            sections.insert(gestures()),
        ])
    }

    fn info(&self) -> page::Info {
        page::Info::new("touchpad", "input-touchpad-symbolic")
            .title(fl!("touchpad"))
            .description(fl!("xdg-entry-touchpad-comment"))
    }
}

impl page::AutoBind<crate::pages::Message> for Page {}

fn touchpad() -> Section<crate::pages::Message> {
    crate::slab!(descriptions {
        primary_button = fl!("primary-button");
        primary_button_desc = fl!("primary-button", "desc");
        touchpad_speed = fl!("touchpad", "speed");
        acceleration = fl!("touchpad", "acceleration");
        acceleration_desc = fl!("acceleration-desc");
        disable_while_typing = fl!("disable-while-typing");
    });

    Section::default()
        .descriptions(descriptions)
        .view::<Page>(move |binder, _page, section| {
            let descriptions = &section.descriptions;
            let input = binder.page::<super::Page>().expect("input page not found");

            settings::section()
                .title(&section.title)
                .add(
                    settings::item::builder(&descriptions[primary_button])
                        .description(&descriptions[primary_button_desc])
                        .flex_control(
                            cosmic::widget::segmented_control::horizontal(
                                &input.touchpad_primary_button,
                            )
                            .minimum_button_width(0)
                            .on_activate(|x| Message::PrimaryButtonSelected(x, true)),
                        ),
                )
                .add(
                    settings::item::builder(&descriptions[touchpad_speed]).flex_control({
                        let value = (input
                            .input_touchpad
                            .acceleration
                            .as_ref()
                            .map_or(0.0, |x| x.speed)
                            + 0.81)
                            * 70.71;

                        let slider = widget::slider(1.0..=100.0, value, |value| {
                            Message::SetMouseSpeed((value / 70.71) - 0.81, true)
                        })
                        .width(Length::Fill)
                        .breakpoints(&[50.0])
                        .apply(widget::container)
                        .max_width(250);

                        row::with_capacity(2)
                            .align_y(Alignment::Center)
                            .spacing(8)
                            .push(
                                text::body(format!("{:.0}", value.round()))
                                    .width(Length::Fixed(22.0))
                                    .align_x(Alignment::Center),
                            )
                            .push(slider)
                    }),
                )
                .add(
                    settings::item::builder(&descriptions[acceleration])
                        .description(&descriptions[acceleration_desc])
                        .toggler(
                            input
                                .input_touchpad
                                .acceleration
                                .as_ref()
                                .is_none_or(|x| x.profile == Some(AccelProfile::Adaptive)),
                            |x| Message::SetAcceleration(x, true),
                        ),
                )
                .add(
                    settings::item::builder(&descriptions[disable_while_typing]).toggler(
                        input
                            .input_touchpad
                            .disable_while_typing
                            .unwrap_or_else(|| {
                                CosmicCompConfig::default()
                                    .input_touchpad
                                    .disable_while_typing
                                    .unwrap_or(true)
                            }),
                        |enabled| Message::DisableWhileTyping(enabled, true),
                    ),
                )
                .apply(Element::from)
                .map(crate::pages::Message::Input)
        })
}

fn click_behavior() -> Section<crate::pages::Message> {
    crate::slab!(descriptions {
        click_finger = fl!("click-behavior", "click-finger");
        button_areas = fl!("click-behavior", "button-areas");
        tap_to_click = fl!("tap-to-click");
        tap_and_drag = fl!("tap-and-drag");
        drag_lock = fl!("drag-lock");
        _tap_to_click_desc = fl!("tap-to-click", "desc");
    });

    Section::default()
        .title(fl!("click-behavior"))
        .descriptions(descriptions)
        .view::<Page>(move |binder, _page, section| {
            let descriptions = &section.descriptions;
            let page = binder
                .page::<super::Page>()
                .expect("input devices page not found");
            let tap_enabled = page
                .input_touchpad
                .tap_config
                .as_ref()
                .is_some_and(|x| x.enabled);

            settings::section()
                .title(&*section.title)
                // Secondary click via two fingers, and middle-click via three fingers
                .add(settings::item::builder(&descriptions[click_finger]).radio(
                    ClickMethod::Clickfinger,
                    page.input_touchpad.click_method,
                    |option| Message::SetSecondaryClickBehavior(Some(option), true),
                ))
                // Secondary and middle-click via button areas.
                .add(settings::item::builder(&descriptions[button_areas]).radio(
                    ClickMethod::ButtonAreas,
                    page.input_touchpad.click_method,
                    |option| Message::SetSecondaryClickBehavior(Some(option), true),
                ))
                .add(
                    settings::item::builder(&descriptions[tap_to_click])
                        .toggler(tap_enabled, Message::TapToClick),
                )
                .add_maybe(if tap_enabled {
                    Some(
                        settings::item::builder(&descriptions[tap_and_drag]).toggler(
                            page.input_touchpad
                                .tap_config
                                .as_ref()
                                .is_some_and(|x| x.drag),
                            Message::TapAndDrag,
                        ),
                    )
                } else {
                    None
                })
                .add_maybe(if tap_enabled {
                    Some(
                        settings::item::builder(&descriptions[drag_lock]).toggler(
                            page.input_touchpad
                                .tap_config
                                .as_ref()
                                .is_some_and(|x| x.drag_lock),
                            Message::DragLock,
                        ),
                    )
                } else {
                    None
                })
                .apply(Element::from)
                .map(crate::pages::Message::Input)
        })
}

fn scrolling() -> Section<crate::pages::Message> {
    crate::slab!(descriptions {
        edge = fl!("scrolling", "edge");
        natural = fl!("scrolling", "natural");
        natural_desc = fl!("scrolling", "natural-desc");
        scroll_speed = fl!("scrolling", "speed");
        two_finger = fl!("scrolling", "two-finger");
    });

    Section::default()
        .title(fl!("scrolling"))
        .descriptions(descriptions)
        .view::<Page>(move |binder, _page, section| {
            let descriptions = &section.descriptions;
            let page = binder
                .page::<super::Page>()
                .expect("input devices page not found");

            settings::section()
                .title(&section.title)
                // Two-finger scrolling toggle
                .add(
                    settings::item::builder(&descriptions[two_finger]).radio(
                        ScrollMethod::TwoFinger,
                        page.input_touchpad
                            .scroll_config
                            .as_ref()
                            .and_then(|x| x.method),
                        |option| Message::SetScrollMethod(Some(option), true),
                    ),
                )
                // Edge scrolling toggle
                .add(
                    settings::item::builder(&descriptions[edge]).radio(
                        ScrollMethod::Edge,
                        page.input_touchpad
                            .scroll_config
                            .as_ref()
                            .and_then(|x| x.method),
                        |option| Message::SetScrollMethod(Some(option), true),
                    ),
                )
                // Scroll speed slider
                .add(settings::item(&descriptions[scroll_speed], {
                    let value = page
                        .input_touchpad
                        .scroll_config
                        .as_ref()
                        .and_then(|x| x.scroll_factor)
                        .unwrap_or(1.)
                        .log(2.)
                        * 10.0
                        + 50.0;

                    let slider = widget::slider(1.0..=100.0, value, |value| {
                        Message::SetScrollFactor(2f64.powf((value - 50.0) / 10.0), true)
                    })
                    .width(Length::Fill)
                    .breakpoints(&[50.0])
                    .apply(widget::container)
                    .max_width(250);

                    row::with_capacity(2)
                        .align_y(Alignment::Center)
                        .spacing(8)
                        .push(
                            text::body(format!("{:.0}", value.round()))
                                .width(Length::Fixed(22.0))
                                .align_x(Alignment::Center),
                        )
                        .push(slider)
                }))
                // Natural scrolling toggle
                .add(
                    settings::item::builder(&descriptions[natural])
                        .description(&descriptions[natural_desc])
                        .toggler(
                            page.input_touchpad
                                .scroll_config
                                .as_ref()
                                .is_some_and(|conf| conf.natural_scroll.unwrap_or(true)),
                            |enabled| Message::SetNaturalScroll(enabled, true),
                        ),
                )
                .apply(Element::from)
                .map(crate::pages::Message::Input)
        })
}

fn gestures() -> Section<crate::pages::Message> {
    crate::slab!(descriptions {
        three_up = fl!("gestures", "three-finger-up");
        three_down = fl!("gestures", "three-finger-down");
        three_left = fl!("gestures", "three-finger-left");
        three_right = fl!("gestures", "three-finger-right");
        four_up = fl!("gestures", "four-finger-up");
        four_down = fl!("gestures", "four-finger-down");
        four_left = fl!("gestures", "four-finger-left");
        four_right = fl!("gestures", "four-finger-right");
        swipe_distance = fl!("swipe-distance");
        swipe_distance_desc = fl!("swipe-distance", "desc");
        reset = fl!("reset-gestures");
    });

    Section::default()
        .title(fl!("gestures"))
        .descriptions(descriptions)
        .view::<Page>(move |binder, page, section| {
            let descriptions = &section.descriptions;
            let input = binder.page::<super::Page>().expect("input page not found");
            let gestures = input.touchpad_gestures();
            let actions = gesture_actions();

            let rows = [
                (
                    three_left,
                    3,
                    SwipeDirection::Left,
                    &gestures.three_finger.swipe_left,
                ),
                (
                    three_right,
                    3,
                    SwipeDirection::Right,
                    &gestures.three_finger.swipe_right,
                ),
                (
                    three_up,
                    3,
                    SwipeDirection::Up,
                    &gestures.three_finger.swipe_up,
                ),
                (
                    three_down,
                    3,
                    SwipeDirection::Down,
                    &gestures.three_finger.swipe_down,
                ),
                (
                    four_left,
                    4,
                    SwipeDirection::Left,
                    &gestures.four_finger.swipe_left,
                ),
                (
                    four_right,
                    4,
                    SwipeDirection::Right,
                    &gestures.four_finger.swipe_right,
                ),
                (
                    four_up,
                    4,
                    SwipeDirection::Up,
                    &gestures.four_finger.swipe_up,
                ),
                (
                    four_down,
                    4,
                    SwipeDirection::Down,
                    &gestures.four_finger.swipe_down,
                ),
            ];

            let mut section_widget = settings::section().title(&section.title);
            for (label, fingers, direction, current) in rows {
                let selected = actions.iter().position(|a| a == current);
                section_widget =
                    section_widget.add(settings::item::builder(&descriptions[label]).control(
                        widget::dropdown::popup_dropdown(
                            &page.gesture_action_labels,
                            selected,
                            move |i| {
                                Message::SetGesture(
                                    fingers,
                                    direction,
                                    gesture_actions()[i].clone(),
                                )
                            },
                            cosmic::iced::window::Id::RESERVED,
                            Message::Surface,
                            |a| crate::app::Message::PageMessage(crate::pages::Message::Input(a)),
                        ),
                    ));
            }

            let distance = gestures.swipe_distance();
            section_widget
                .add(
                    settings::item::builder(&descriptions[swipe_distance])
                        .description(&descriptions[swipe_distance_desc])
                        .flex_control({
                            let slider = widget::slider(50.0..=1000.0, distance, |value| {
                                Message::SetSwipeDistance(value)
                            })
                            .step(10.0)
                            .width(Length::Fill)
                            .breakpoints(&[150.0])
                            .apply(widget::container)
                            .max_width(250);

                            row::with_capacity(2)
                                .align_y(Alignment::Center)
                                .spacing(8)
                                .push(
                                    text::body(format!("{:.0}", distance))
                                        .width(Length::Fixed(36.0))
                                        .align_x(Alignment::Center),
                                )
                                .push(slider)
                        }),
                )
                .add(settings::item::builder(&descriptions[reset]).control(
                    widget::button::standard(&descriptions[reset]).on_press(Message::ResetGestures),
                ))
                .apply(Element::from)
                .map(crate::pages::Message::Input)
        })
}
