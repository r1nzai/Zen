//! Where you are in a few steps: Zen's Stepper and Step.

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    StyleRefinement, Styled, Window, div, prelude::*, px, relative,
};

use crate::{
    ActiveLocale, ActiveTheme, Icon, IconName, ZenTextExt, animated_value, css_shadow, ease,
    styles::transition,
    text::{SM, at_least},
};

/// Numbered steps in a row, joined by lines that fill as steps are done.
#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    value: usize,
    steps: Vec<Step>,
    style: StyleRefinement,
}

/// A step's label (children), and a muted line under it on wider windows.
#[derive(Default)]
pub struct Step {
    description: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Step {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }
}

impl ParentElement for Step {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Stepper {
    /// `value`: the current step from 0; the number of steps once all are done.
    pub fn new(
        id: impl Into<ElementId>,
        value: usize,
        steps: impl IntoIterator<Item = Step>,
    ) -> Self {
        Self {
            id: id.into(),
            value,
            steps: steps.into_iter().collect(),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for Stepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme().tokens;
        let wide = at_least(window, SM);
        let value = self.value;
        let (muted, foreground) = (t.muted_foreground.color(1.0), t.foreground.color(1.0));
        let inset = |color| css_shadow(color, 0.0, 0.0, 0.0, 1.0, true);
        let count = self.steps.len();
        let steps: Vec<_> = self
            .steps
            .into_iter()
            .enumerate()
            .map(|(i, step)| {
                let (done, current) = (i < value, i == value);
                let id = crate::child_id(&self.id, i);
                let said = if done {
                    "done"
                } else if current {
                    ""
                } else {
                    "not started"
                };
                let item = id.clone();
                let line = (i > 0).then(|| {
                    let to = if i <= value { 1.0 } else { 0.0 };
                    let line_id = (id.clone(), "line");
                    let fill = animated_value(line_id, to, to, 500, ease::out_soft(), window, cx);
                    div()
                        .absolute()
                        .left(relative(-0.5))
                        .right(relative(0.5))
                        .top(px(14.0))
                        .px_5()
                        .child(
                            div()
                                .h(px(1.0))
                                .bg(t.tint.color(0.1))
                                .child(div().h_full().w(relative(fill)).bg(t.primary.color(1.0))),
                        )
                });
                let (bg, color, shadows) = if done {
                    (
                        t.primary.color(1.0),
                        t.primary_foreground.color(1.0),
                        vec![],
                    )
                } else if current {
                    let glow = t.glow.color(0.7 * t.glow_k());
                    (
                        t.primary.color(0.15),
                        foreground,
                        vec![
                            inset(t.primary.color(0.5)),
                            css_shadow(glow, 0.0, 0.0, 18.0, -2.0, false),
                        ],
                    )
                } else {
                    (t.tint.color(0.05), muted, vec![inset(t.tint.color(0.12))])
                };
                let circle = transition(
                    div()
                        .id((id, "circle"))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size_7()
                        .rounded_full()
                        .bg(bg)
                        .text_color(color)
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .tabular_nums()
                        .shadow(shadows),
                    300,
                )
                .map(|c| {
                    if done {
                        c.child(Icon::new(IconName::CheckMicro).size(px(14.0)))
                    } else {
                        c.child((i + 1).to_string())
                    }
                });
                div()
                    .id(item)
                    .role(Role::ListItem)
                    .aria_position_in_set(i + 1)
                    .aria_size_of_set(count)
                    .aria_current(current)
                    .when(!said.is_empty(), |step| step.aria_description(said))
                    .relative()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .text_center()
                    .children(line)
                    .child(circle)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .px_1()
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .line_height(px(20.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(if done || current { foreground } else { muted })
                                    .children(step.children),
                            )
                            .children(step.description.filter(|_| wide).map(|description| {
                                div()
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(muted)
                                    .child(description)
                            })),
                    )
            })
            .collect();
        let mut root = div()
            .id(self.id)
            .role(Role::List)
            .aria_label(cx.locale().messages.progress())
            .flex()
            .w_full()
            .items_start();
        root.style().refine(&self.style);
        root.children(steps)
    }
}
