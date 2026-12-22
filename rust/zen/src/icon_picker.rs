use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, Hsla, IntoElement, RenderOnce, Role,
    SharedString, StyleRefinement, Toggled, Window, div, prelude::*, px,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, Popover, PopupTrigger, TextSize, Tokens, ZenTextExt,
    child_id,
    interaction::{OneOf, control_focus, kept},
    popover::OnToggle,
    popup::OnOpen,
    styles::{ring, transition},
    swatches::{over, swatch},
};

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// An icon to pick.
#[derive(Clone)]
pub struct IconOption {
    value: SharedString,
    label: SharedString,
    draw: Draw,
}

impl IconOption {
    /// `draw` makes the picture, 18px or so, in the text colour it's given.
    pub fn new(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            draw: Rc::new(draw),
        }
    }

    pub fn icon(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
    ) -> Self {
        Self::new(value, label, move |_, _| {
            Icon::new(icon).size(px(20.0)).into_any_element()
        })
    }

    pub fn emoji(
        value: impl Into<SharedString>,
        label: impl Into<SharedString>,
        emoji: impl Into<SharedString>,
    ) -> Self {
        let emoji = emoji.into();
        Self::new(value, label, move |_, _| emoji.clone().into_any_element())
    }
}

/// A colour to give it.
#[derive(Clone, Debug)]
pub struct IconColor {
    value: SharedString,
    label: Option<SharedString>,
    color: Hsla,
}

impl IconColor {
    /// `value` is what's stored, e.g. "blue".
    pub fn new(value: impl Into<SharedString>, color: Hsla) -> Self {
        Self {
            value: value.into(),
            label: None,
            color,
        }
    }

    /// Its name; the locale's for the chart colours, else the value, by default.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// The chart palette, so a category's colour matches it in charts.
pub fn icon_colors(t: &Tokens) -> Vec<IconColor> {
    vec![
        IconColor::new("blue", t.chart_1),
        IconColor::new("orange", t.chart_2),
        IconColor::new("teal", t.chart_3),
        IconColor::new("amber", t.chart_4),
        IconColor::new("pink", t.chart_5),
        IconColor::new("green", t.chart_6),
        IconColor::new("violet", t.chart_7),
        IconColor::new("red", t.chart_8),
    ]
}

/// What's picked: an icon's value, and a colour's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IconChoice {
    pub icon: SharedString,
    pub color: Option<SharedString>,
}

impl IconChoice {
    pub fn new(icon: impl Into<SharedString>, color: impl Into<SharedString>) -> Self {
        Self {
            icon: icon.into(),
            color: Some(color.into()),
        }
    }
}

type OnChoice = Rc<dyn Fn(&IconChoice, &mut Window, &mut App)>;

/// Pick an icon and a colour for something, e.g. a spending category: a button showing the choice
/// opens a grid of icons and a row of colours. Icons are yours (emoji work); colours default to
/// the chart palette. Both are radio groups, so arrow keys move through them.
#[derive(IntoElement)]
pub struct IconPicker {
    id: ElementId,
    label: SharedString,
    icons: Vec<IconOption>,
    colors: Option<Vec<IconColor>>,
    value: Option<IconChoice>,
    default_value: IconChoice,
    default_open: bool,
    on_change: Option<OnChoice>,
    on_open_change: Option<OnOpen>,
    style: StyleRefinement,
}

impl IconPicker {
    /// `label` says what it's the icon of, e.g. "Category icon"; the button also says the choice.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icons: impl IntoIterator<Item = IconOption>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icons: icons.into_iter().collect(),
            colors: None,
            value: None,
            default_value: IconChoice::default(),
            default_open: false,
            on_change: None,
            on_open_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// In place of the chart palette; none for icons alone.
    pub fn colors(mut self, colors: impl IntoIterator<Item = IconColor>) -> Self {
        self.colors = Some(colors.into_iter().collect());
        self
    }

    /// The choice, when you keep it.
    pub fn value(mut self, value: IconChoice) -> Self {
        self.value = Some(value);
        self
    }

    /// The first choice, when it keeps its own.
    pub fn default_value(mut self, value: IconChoice) -> Self {
        self.default_value = value;
        self
    }

    /// Open when it first appears.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&IconChoice, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn on_open_change(mut self, f: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(f));
        self
    }
}

/// Styles the button.
impl gpui::Styled for IconPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for IconPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let m = cx.locale().messages;
        let colors = self.colors.unwrap_or_else(|| icon_colors(&t));
        let names: Vec<SharedString> = colors
            .iter()
            .map(|c| c.label.clone().unwrap_or_else(|| m.colour_name(&c.value)))
            .collect();
        let default = self.default_value;
        let (value, store) = kept(&self.id, "value", self.value, || default, window, cx);
        let icon = self.icons.iter().find(|i| i.value == value.icon);
        let color = value
            .color
            .as_ref()
            .and_then(|v| colors.iter().position(|c| c.value == *v));
        let tint = color.map_or(t.muted_foreground.color(1.0), |i| colors[i].color);
        let says: Vec<&str> = icon
            .map(|i| i.label.as_ref())
            .into_iter()
            .chain(color.map(|i| names[i].as_ref()))
            .collect();
        let says = if says.is_empty() {
            m.none()
        } else {
            says.join(", ").into()
        };
        let trigger = IconTrigger {
            id: self.id.clone(),
            label: format!("{}: {says}", self.label).into(),
            draw: icon.map(|i| i.draw.clone()),
            tint,
            open: false,
            toggle: None,
            style: self.style,
        };
        let on_change = self.on_change;
        let set: OnChoice = Rc::new(move |choice, window, cx| {
            store.update(cx, |v, _| *v = choice.clone());
            if let Some(f) = &on_change {
                f(choice, window, cx);
            }
            window.refresh();
        });
        let (id, icons) = (self.id, self.icons);
        Popover::new((id.clone(), "popover"))
            .trigger(trigger)
            .default_open(self.default_open)
            .when_some(self.on_open_change, |p, f| {
                p.on_open_change(move |open, window, cx| f(open, window, cx))
            })
            .aria_label(self.label)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .w(px(288.0))
            .p(px(12.0))
            .content(move |window, cx| {
                let mut groups = Vec::new();
                if !colors.is_empty() {
                    let set = set.clone();
                    groups.push(color_row(&id, colors, names, &value, set, window, cx));
                }
                groups.push(icon_grid(&id, icons, &value, tint, set, window, cx));
                groups
            })
    }
}

/// A group of radios under its name.
fn named(id: ElementId, name: SharedString, muted: Hsla, options: impl IntoElement) -> AnyElement {
    div()
        .id(id)
        .role(Role::RadioGroup)
        .aria_label(name.clone())
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(div().text(TextSize::Xs).text_color(muted).child(name))
        .child(options)
        .into_any_element()
}

fn color_row(
    id: &ElementId,
    colors: Vec<IconColor>,
    names: Vec<SharedString>,
    value: &IconChoice,
    set: OnChoice,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let muted = cx.theme().tokens.muted_foreground.color(1.0);
    let id: ElementId = (id.clone(), "colors").into();
    let icon = value.icon.clone();
    let group = OneOf::new(
        &id,
        colors.iter().map(|c| c.value.clone()).collect(),
        vec![true; colors.len()],
        Some(value.color.clone()),
        None,
        Some(Rc::new(move |color: &SharedString, window, cx| {
            let choice = IconChoice {
                icon: icon.clone(),
                color: Some(color.clone()),
            };
            set(&choice, window, cx);
        })),
        window,
        cx,
    );
    let circles: Vec<_> = colors
        .iter()
        .zip(names)
        .enumerate()
        .map(|(i, (c, name))| {
            let fill = over().rounded_full().bg(c.color);
            swatch(&id, &group, i, name, None, fill, window, cx)
        })
        .collect();
    let row = div().flex().flex_wrap().gap(px(6.0)).children(circles);
    named(id, cx.locale().messages.colour(), muted, row)
}

fn icon_grid(
    id: &ElementId,
    icons: Vec<IconOption>,
    value: &IconChoice,
    tint: Hsla,
    set: OnChoice,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let t = cx.theme().tokens;
    let id: ElementId = (id.clone(), "icons").into();
    let color = value.color.clone();
    let group = OneOf::new(
        &id,
        icons.iter().map(|i| i.value.clone()).collect(),
        vec![true; icons.len()],
        Some(Some(value.icon.clone())),
        None,
        Some(Rc::new(move |icon: &SharedString, window, cx| {
            let choice = IconChoice {
                icon: icon.clone(),
                color: color.clone(),
            };
            set(&choice, window, cx);
        })),
        window,
        cx,
    );
    let hover = t.tint.color(0.07);
    let cells: Vec<_> = icons
        .into_iter()
        .enumerate()
        .map(|(i, option)| {
            let chosen = group.chosen == Some(i);
            let focus = group.focus(i);
            let focused = focus.is_focused(window) && window.last_input_was_keyboard();
            let (click, keys) = (group.clone(), group.clone());
            transition(
                div()
                    .id(child_id(&id, i))
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(40.0))
                    .rounded(px(t.radius))
                    .text(TextSize::Lg)
                    .map(|cell| {
                        if chosen {
                            cell.bg(tint.alpha(tint.a * 0.22)).text_color(tint)
                        } else {
                            cell.hover(move |s| s.bg(hover))
                        }
                    })
                    .shadow(focused.then(|| ring(&t)).into_iter().collect()),
                150,
            )
            .role(Role::RadioButton)
            .aria_label(option.label)
            .aria_toggled(if chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_position_in_set(i + 1)
            .aria_size_of_set(group.len())
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus)
            .on_click(move |_, window, cx| click.pick(i, window, cx))
            .on_key_down(move |event, window, cx| keys.on_key(i, event, window, cx))
            .child((option.draw)(window, cx))
        })
        .collect();
    let grid = div().grid().grid_cols(6).gap(px(4.0)).children(cells);
    let muted = t.muted_foreground.color(1.0);
    named(id, cx.locale().messages.icon(), muted, grid)
}

/// The choice, which opens the picker.
#[derive(IntoElement)]
struct IconTrigger {
    id: ElementId,
    label: SharedString,
    draw: Option<Draw>,
    tint: Hsla,
    open: bool,
    toggle: Option<OnToggle>,
    style: StyleRefinement,
}

impl PopupTrigger for IconTrigger {
    fn opens(
        mut self,
        open: bool,
        toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open = open;
        self.toggle = Some(Rc::new(toggle));
        self
    }
}

impl RenderOnce for IconTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let (focus, visible) = control_focus(&self.id, window, cx);
        let mut button = transition(
            div()
                .id(self.id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(40.0))
                .rounded(px(t.radius + 2.0))
                .bg(self.tint.alpha(self.tint.a * 0.18))
                .text(TextSize::Lg)
                .text_color(self.tint)
                .shadow(visible.then(|| ring(&t)).into_iter().collect()),
            150,
        );
        button.style().refine(&self.style);
        let picture = self.draw.map(|draw| draw(window, cx));
        button
            .role(Role::Button)
            .aria_label(self.label)
            .aria_expanded(self.open)
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .children(picture)
            .when_some(self.toggle, |b, toggle| {
                b.on_click(move |event, window, cx| toggle(event, window, cx))
            })
    }
}
