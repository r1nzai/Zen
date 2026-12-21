//! Zen for GPUI: Zen's components in dark glass, in lockstep with Zen for the web.

mod alert;
mod animated_number;
mod avatar;
mod backdrop;
mod badge;
mod breadcrumbs;
mod button;
mod card;
mod chip;
mod color;
mod empty_state;
mod glass;
mod header;
mod icon;
mod icons;
mod inset;
mod interaction;
pub mod intl;
mod kbd;
mod locale;
mod macros;
mod marquee;
mod messages;
mod meter;
mod motion;
mod page_header;
mod pointer;
mod progress_ring;
mod separator;
mod skeleton;
mod sparkline;
mod spinner;
mod status_pill;
mod styles;
mod text;
mod theme;
mod timeline;
mod tokens;
mod trend;

pub use alert::Alert;
pub use animated_number::AnimatedNumber;
pub use avatar::Avatar;
pub use backdrop::{Backdrop, Pattern};
pub use badge::{Badge, BadgeVariant, Tone};
pub use breadcrumbs::{Breadcrumb, Breadcrumbs};
pub use button::{Button, ButtonSize, ButtonTone, ButtonVariant};
pub use card::{Card, CardDescription, CardHeader, CardTitle, Stat, StatRow};
pub use chip::Chip;
pub use color::{Oklch, Shadow, css_shadow};
pub use empty_state::EmptyState;
pub use glass::GlassExt;
pub use header::Header;
pub use icon::Icon;
pub use icons::IconName;
pub use inset::Inset;
pub use kbd::Kbd;
pub use locale::{ActiveLocale, Locale, set_locale};
pub use marquee::{Marquee, MarqueeTrigger};
pub use messages::{English, Messages};
pub use meter::{Meter, MeterTone};
pub use motion::{Motion, MotionExt, Pose, Spring, animated_value, ease, seen_since};
pub use page_header::PageHeader;
pub use pointer::{GlowEdge, GlowEdgeExt, pointer_light};
pub use progress_ring::ProgressRing;
pub use separator::{Orientation, Separator};
pub use skeleton::Skeleton;
pub use sparkline::{Sparkline, SparklineTone};
pub use spinner::Spinner;
pub use status_pill::{StatusPill, StatusPillAction};
pub use styles::FieldSize;
pub use text::{TextSize, ZenTextExt};
pub use theme::{ActiveTheme, Theme, init};
pub use timeline::{Timeline, TimelineItem};
pub use tokens::Tokens;

/// The id of a component's `n`th part.
pub(crate) fn child_id(id: &gpui::ElementId, n: usize) -> gpui::ElementId {
    gpui::ElementId::from((id.clone(), gpui::SharedString::from(n.to_string())))
}
pub use trend::{Good, Trend};
