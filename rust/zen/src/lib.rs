//! Zen for GPUI: Zen's components in dark glass, in lockstep with Zen for the web.

mod accordion;
mod alert;
mod animated_number;
mod avatar;
mod backdrop;
mod badge;
mod breadcrumbs;
mod button;
mod button_group;
mod calendar;
mod calendar_heatmap;
mod canvas;
mod card;
mod carousel;
mod chart;
mod checkbox;
mod chip;
mod clock;
mod code_block;
mod code_input;
mod collapse;
mod color;
mod color_picker;
mod column_head;
mod combobox;
mod command_palette;
mod date_picker;
mod dialog;
mod disclosure;
mod drop_shadow;
mod edit;
mod editable_cell;
mod editor;
mod empty_state;
mod field;
mod field_context;
mod field_frame;
mod field_trigger;
mod file_drop;
mod filter_bar;
mod fold;
mod glass;
mod header;
mod hover_card;
mod icon;
mod icon_picker;
mod icons;
mod image_viewer;
mod indicator;
mod input;
mod input_group;
mod inset;
mod interaction;
pub mod intl;
mod item_highlight;
mod kbd;
mod keypad;
mod load_more;
mod locale;
mod macros;
mod marquee;
mod menu;
mod messages;
mod meter;
mod money_input;
mod month_picker;
mod motion;
mod moves;
mod navigation_menu;
mod number_field;
mod options;
mod page_header;
mod page_tab;
mod page_transition;
mod pagination;
mod pickers;
mod pills;
mod player_bar;
mod pointer;
mod popover;
mod popup;
mod popup_panel;
mod pressable;
mod progress_ring;
mod radio_cards;
mod radio_group;
mod repeat;
mod repeat_picker;
mod resizable;
mod rounded_clip;
mod scroll;
mod seek_bar;
mod segmented;
mod select;
mod separator;
mod side_nav;
mod skeleton;
mod slider;
mod sliding;
mod sortable;
mod sparkline;
mod spinner;
mod status_pill;
mod stepper;
mod styles;
mod swap;
mod swatches;
mod swipe;
mod tab_bar;
mod table;
mod table_of_contents;
mod tabs;
mod tag_input;
mod text;
mod textarea;
mod theme;
mod theme_settings;
mod theme_toggle;
mod theme_wave;
mod themed;
mod time_field;
mod timeline;
mod toast;
mod toast_card;
mod toggle;
mod toggle_group;
mod tokens;
mod toolbar;
mod tooltip;
mod tree;
mod trend;
mod typeahead;

pub use accordion::{Accordion, AccordionItem};
pub use alert::Alert;
pub use animated_number::{AnimatedMoney, AnimatedNumber};
pub use avatar::Avatar;
pub use backdrop::{Backdrop, Pattern};
pub use badge::{Badge, BadgeVariant, Tone};
pub use breadcrumbs::{Breadcrumb, Breadcrumbs};
pub use button::{Button, ButtonSize, ButtonTone, ButtonVariant};
pub use button_group::ButtonGroup;
pub use calendar::{Calendar, RangeCalendar};
pub use calendar_heatmap::CalendarHeatmap;
pub use canvas::{Canvas, CanvasItem, CanvasItemRect};
pub use card::{Card, CardDescription, CardHeader, CardTitle, Stat, StatRow};
pub use carousel::{
    Carousel, CarouselContent, CarouselControls, CarouselDots, CarouselItem, CarouselNext,
    CarouselPrevious, use_carousel,
};
pub use chart::{
    AllocationBar, Chart, ChartPalette, ChartPart, ChartReference, ChartSeries, ChartTooltipCard,
    DonutChart, nice_ticks,
};
pub use checkbox::Checkbox;
pub use chip::Chip;
pub use clock::{now, set_clock, today};
pub use code_block::{CodeBlock, CodeToken};
pub use code_input::CodeInput;
pub use collapse::Collapse;
pub use color::{Oklch, Shadow, css_shadow, format_hex, parse_hex};
pub use color_picker::{ColorPanel, ColorPicker, ColorSwatch};
pub use column_head::ColumnHead;
pub use combobox::{Combobox, ComboboxItem};
pub use command_palette::{CommandItem, CommandPalette};
pub use date_picker::{DatePicker, DateRangePicker};
pub use dialog::{
    ConfirmDialog, Dialog, DialogClose, DialogFooter, DialogPanel, DialogSize, SheetSide,
};
pub use disclosure::Disclosure;
pub use drop_shadow::{DropShadow, drop_shadow};
pub use editable_cell::{CloseEditor, EditableCell};
pub use empty_state::EmptyState;
pub use field::{Field, FormMessage};
pub use field_context::FieldControl;
pub use field_frame::FieldFrame;
pub use file_drop::{FileDrop, accepts};
pub use filter_bar::{FilterBar, FilterChip};
pub use glass::GlassExt;
pub use header::Header;
pub use hover_card::HoverCard;
pub use icon::Icon;
pub use icon_picker::{IconChoice, IconColor, IconOption, IconPicker, icon_colors};
pub use icons::IconName;
pub use image_viewer::ImageViewer;
pub use input::Input;
pub use input_group::{InputGroup, InputGroupAddon, InputGroupInput};
pub use inset::Inset;
pub use item_highlight::ItemHighlight;
pub use kbd::Kbd;
pub use keypad::Keypad;
pub use load_more::LoadMore;
pub use locale::{ActiveLocale, Locale, set_locale};
pub use marquee::{Marquee, MarqueePart, MarqueeTrigger};
pub use menu::{
    ContextMenu, Menu, MenuCheckboxItem, MenuEntry, MenuItem, MenuPanel, MenuRadioGroup, MenuSub,
    Menubar,
};
pub use messages::{English, Messages};
pub use meter::{Meter, MeterTone};
pub use money_input::{Conversion, MoneyInput};
pub use month_picker::MonthPicker;
pub use motion::{Motion, MotionExt, Pose, Spring, animated_value, ease, seen_since};
pub use navigation_menu::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};
pub use number_field::{NumberField, NumberFieldChange};
pub use page_header::PageHeader;
pub use page_tab::PageTab;
pub use page_transition::PageTransition;
pub use pagination::{Pagination, page_range};
pub use pills::{Pill, Pills};
pub use player_bar::PlayerBar;
pub use pointer::{GlowEdge, GlowEdgeExt, pointer_light};
pub use popover::{Popover, PopoverClose};
pub use popup::{Align, PopupTrigger, Side};
pub use popup_panel::PopupPanel;
pub use pressable::PressableExt;
pub use progress_ring::ProgressRing;
pub use radio_cards::{RadioCard, RadioCards};
pub use radio_group::{Radio, RadioGroup};
pub use repeat::{MonthDay, Repeat, RepeatUnit, describe_repeat, next_occurrences};
pub use repeat_picker::RepeatPicker;
pub use resizable::{ResizablePanel, ResizablePanelGroup};
pub use rounded_clip::{RoundedClip, rounded_clip};
pub use scroll::{ScrollArea, Scrollbars};
pub use seek_bar::{SeekBar, SeekTimes, format_duration};
pub use segmented::{Segmented, SegmentedItem};
pub use select::{Select, SelectButton, SelectItem, SelectPanel};
pub use separator::{Orientation, Separator};
pub use side_nav::{SideNav, SideNavGroup, SideNavLink};
pub use skeleton::Skeleton;
pub use slider::{RangeSlider, Slider, SliderSize};
pub use sortable::{
    Sortable, SortableHandle, SortableList, SortableNode, use_sortable, use_sortable_tree,
};
pub use sparkline::{Sparkline, SparklineTone};
pub use spinner::Spinner;
pub use status_pill::{StatusPill, StatusPillAction};
pub use stepper::{Step, Stepper};
pub use styles::FieldSize;
pub use tab_bar::{TabBar, TabBarItem};
pub use table::{
    Selection, SelectionBar, SortDirection, Table, TableCell, TableContainer, TableEmpty,
    TableHead, TableRow, TableSort, TableSwipeAction, VirtualList, use_selection, use_sort,
    virtual_columns, virtual_rows,
};
pub use table_of_contents::{Contents, ContentsItem, TableOfContents};
pub use tabs::{Tab, TabPanel, Tabs, TabsVariant};
pub use tag_input::TagInput;
pub use text::{Breakpoint, TextSize, ZenTextExt};
pub use textarea::Textarea;
pub use theme::{ActiveTheme, Theme, init, set_theme};
pub use theme_settings::{
    Intensity, ThemeContrast, ThemeGlow, ThemePreset, ThemeSettings, ThemeTint, Topography,
};
pub use theme_toggle::ThemeToggle;
pub use theme_wave::{ThemeTarget, theme_wave};
pub use themed::Themed;
pub use time_field::{TimeField, TimeOfDay};
pub use timeline::{Timeline, TimelineItem};
pub use toast::{Toast, ToastId, Toaster};
pub use toast_card::{ProgressBar, ToastCard};
pub use toggle::Toggle;
pub use toggle_group::{ToggleGroup, ToggleGroupItem};
pub use tokens::Tokens;
pub use toolbar::{Toolbar, ToolbarSeparator};
pub use tooltip::{Tooltip, TooltipCard};
pub use tree::{Tree, TreeOptions, TreeRowData, flatten_tree, use_tree};
pub use trend::{Good, Trend};

/// The id of a component's `n`th part.
pub(crate) fn child_id(id: &gpui::ElementId, n: usize) -> gpui::ElementId {
    gpui::ElementId::from((id.clone(), gpui::SharedString::from(n.to_string())))
}
