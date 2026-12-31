# Changelog

## Unreleased

### Kotlin

- **Slider**, **RangeSlider**, **SeekBar**: the look and motion of the web's and GPUI's 0.59.0, below. `SeekBar` takes `bubble = false` for none.
- **ProgressRing**: its glow, as the web's and GPUI's in 0.59.1, below.
- **RemoteImage**: a long list of pictures no longer lags more the more are saved (Android, desktop). Each download listed and sorted the whole folder; it's now only done once the folder is over its limit. At most six download at once, a row that scrolls away gives up its place, and a server that stops answering is given up after 30 seconds.

## 0.59.2

### Web and GPUI

- **Slider**, **RangeSlider**, **SeekBar**: the track and the handles grow evenly as they're pointed at. They were drawn on whole pixels, so at 100% the track went from 6px to 8px to 10px in two jumps. At rest and in use they look as before.

### GPUI

- **Slider**, **RangeSlider**, **SeekBar**: at 125% and other scales between, the track and the handle are whole pixels at rest and in use, round one middle. The handle could sit half a pixel off the track.

## 0.59.1

### Web and GPUI

- **ProgressRing**: its glow is round. It was cut off along the ring's square, which on a small ring showed as a square behind it, and on the default one as four flat sides. On a ring under 84px the glow is smaller too, in proportion; from there up it reaches as far as before.

## 0.59.0

### Web and GPUI

- **Slider**, **RangeSlider**, **SeekBar** are thinner and livelier. The track is 6px at rest and grows to 10px while it's pointed at, focused from the keyboard or held (4px and 6px in the small size). The handle is a 14px disc that grows with it, and a narrow pill while it's held. What they take up, the area to grab and where a handle is for a value are as they were.
- They move on Zen's spring. A press on the track, a key, or a value from outside sends the handle there; a drag it follows exactly, and one that takes over on the way does so without a jump. Between steps far apart (over 8px) it glides as it's dragged. With reduced motion everything changes at once.
- While it's held, a handle stays with the pointer whatever value it's given, and goes to its owner's value once let go. An owner that answers late no longer makes it jitter.
- The fill ends at the handle's centre all the way along, not a little before or past it near the ends.
- **SeekBar** is a line with no handle until it's in use. Pointed at, it's shaded up to the pointer and a bubble says the time there; while it's dragged, the time it would land on. `bubble={false}`, `.bubble(false)` for none. A time that jumps (a seek, a chapter) is travelled to; another length is another track, and starts in its place.

### Web

- **Slider**: its input is unseen now, over what's drawn, as SeekBar's was. `className` and `style` go on the box round it, and the rest (an `id`, `aria-*`, a `ref`) on the input, so styles for the input's own `::-webkit-slider-thumb` no longer show. A `ref` works beside form resets and `onValueCommit`.
- **SeekBar** takes `thumbColor` and `valueText`, which it had in its types but passed over.

### GPUI

- **Slider**, **RangeSlider**: a handle picked up off its centre is dragged from there; it used to jump to the pointer on the first move.
- **Slider**: every change of a drag is told to an owner that keeps the value, also one that goes back to the value it still shows.
- **SeekBar**: while it plays it's drawn again only once it has moved on a quarter of a pixel, not for every refresh of the screen. Told the time less often than every 0.15 seconds, it glides on instead of being set back each time.
- `animated_value` asks for no frames until its target first changes.

## 0.58.2

The web library takes the number too; nothing in it changed.

### GPUI

- On r1nzai/gpui `f9747ed7`: change the `rev` in both lines.
- **Backdrop** with contours no longer holds up a window being resized. The lines are drawn for the new size in the background, with the last ones stretched until they're ready, and only one size is kept; each used to stay in graphics memory.

## 0.58.1

The web library takes the number too; nothing in it changed.

### GPUI

- On r1nzai/gpui `6c24888e`: the fork's `zen` branch with Zed's GPUI of 24 December 2026 merged in. Copying and pasting go through `read_clipboard` and `write_clipboard` with `ClipboardKind::Standard`, Zed's new names for the clipboard calls, and the tests advance the clock through their test context, as Zed now asks.

## 0.58.0

The web library goes from 0.27.0 to 0.58.0: from here both have one number.

### Web and GPUI

- **Tooltip**: a window has one, shared by every trigger in it with nothing to wrap them in. It opens once the pointer has rested on a trigger for 400ms (`openDelay`, `open_delay_ms`), so crossing a row of icons shows nothing. From there it goes with the pointer: it glides to the next trigger, eases to its new size and swaps its words, never closing between. For 300ms after the pointer leaves, another still opens at once.
- **Tooltip** closes on a click on its trigger (until the pointer leaves and comes back), on Escape wherever the focus is, on scrolling, as the window loses the focus or the pointer leaves it, as its trigger goes, and as a menu, popover or dialog opens. None opens on a trigger whose own menu is open.
- **Tooltip** has padding and small text of its own, is as wide as its words (320px at most) rather than its trigger, and keeps 8px from the window's edges. Yours still win; take off what you'd set to make up for it.

### Web

- **NavigationMenu**, **Tooltip**: a panel moving on starts in the frame the pointer reaches the next label; one frame could be drawn without it. A centred one no longer drifts as it changes width, and its words don't wrap anew on the way.

### GPUI

- **Input**, **InputGroup**, **Select** and every other field: given corners of its own (`rounded_full()`), a field's focused border and the pointer light along it follow them. They kept the theme's radius, a second outline showing at the ends of a pill.

## 0.57.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **NavigationMenu**: a label's chevron stays muted while its panel is open, as on the web, rather than turning white, and the link to the page you're on keeps its tint while pointed at.
- The mark of the link, tab or row you leave fades at once. After the first change its fade could start over every frame, taking seconds and redrawing all the while.
- **NavigationMenu**, **MenuSub**: a long press that moved a little closed the panel the pointer had opened.
- Glows and shadows are as even at the corners and ends of a box as along its sides, as in a browser. Around a button or a toast they were up to a third too faint there.
- **Less drawing, the same look**: glass blurs only what shows through it (three panels on a 4K screen take a third of the GPU time they did), and a popup that has faded out takes none.
- **Spinner**, **Skeleton**, **Marquee** stop redrawing the window while scrolled out of view, and cards that glow under the pointer redraw only when it can reach them.
- **MenuPanel**: once its owner stops saying which item is lit, none is.
- The gallery shows the parts added since 0.31.0, under "Parts by themselves".
- The engine is at a new `rev`: change it in both lines.

## 0.56.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- The docs, notes and tests of the parts added since 0.31.0 use general examples, not one app's.

## 0.56.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **PopupPanel::on**: the popup panel's look on an element its owner already has, such as a chip that follows the pointer during a drag.

## 0.55.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **PopupPanel**: a popup's panel by itself (the popover's glass, blur, radius and shadow), for an app that places and opens its own flyouts, task lists or command palette.

## 0.54.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Card** has `id` and `element`: a named card takes what its owner adds after Zen's look (how it is read out, its keys, its scrolling, what tests find it by).

## 0.53.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **ColumnHead**: a column's heading over a long list its owner draws, in the table heading's small spaced capitals, with an arrow the way the list is sorted by it and its place when sorted by several. Its owner sizes and moves the columns and says what a press does.

## 0.52.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **ItemHighlight**: the highlight of an item in a long list or grid its owner draws (a long list's rows, a gallery's tiles): the selection in the accent while the list has the focus and in grey without it, the keyboard cursor's ring, and the pointer's hover. On the item itself, or as a layer under its content.

## 0.51.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **PageTab**: a tab of an app's open pages, as a browser's. The current one wears the page's own surface (`page`, Zen's card by default) so it reads as joined to it; the others are quiet until pointed at. `focusable(false)` and `into_owned_div` for tabs whose owner keeps the keys, and `active_colors` for a mark that moves between tabs.

## 0.50.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **ToastCard**: a toast's card by itself (glass, the tone's edge and glow, the pointer's light), for an app that places, stacks and times its own toasts.
- **ProgressBar**: a thin bar for how far a job is, grey while it's paused.

## 0.49.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **SideNavLink** has `into_owned_div`: the link as a row its owner keeps the keys for, with no window needed, for an owner that draws its rows where it has only its own context.

## 0.48.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **SideNavLink** has `focusable(false)`, for a row whose owner keeps the keys and names its role (a tree's row): no Tab stop, no focus ring, not read as a link. `into_div` gives the link itself to build on in place, and `active_colors` the current link's fill and edge, for an owner that draws the mark moving between links.

## 0.47.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **FieldFrame** has `into_div`: the box itself, for an owner that builds the rest of it in place, on a long chain of handlers that need its own context.

## 0.46.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Scrollbars** has `to_window_edge`: the vertical one takes the pointer as far as the right edge of a maximized window, when that's near, so the screen's edge reaches it.

## 0.45.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Scrollbars**: Zen's scrollbars by themselves, for a box its owner scrolls itself (a list that makes only the rows in view), over the edges of the box they're put in. `reach` lets the vertical one take the pointer past its edge, for one beside the edge of a maximized window.

## 0.44.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **FieldFrame** has `element`, to add what's the app's own to the box it draws (its keys, what a press in it does).

## 0.43.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **FieldFrame**: a text field's box by itself, around a text box its owner edits itself (and its icon or clear button), glowing while `focused`.

## 0.42.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **TooltipCard**: a tooltip's card by itself, with no trigger or hover of its own, for an owner that shows it, e.g. in GPUI's own `.tooltip(...)`.

## 0.41.2

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Menu**'s separators are told to screen readers, as lines between its groups.

## 0.41.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel**'s items give way to its header and footer when it's too tall: they scroll between them (they ran under the footer).

## 0.41.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** has `header` and `footer`, shown above and below its items and kept in view while they scroll (a note, a row of buttons).

## 0.40.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **SelectPanel**'s rows in a `uniform` list are as wide as the list (they were as wide as their text).

## 0.40.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **SelectButton** has `track_focus`, to take the focus with its owner's handle, for an owner that moves the focus to it.

## 0.39.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **SelectButton** and **SelectPanel**: a Select's field and its list apart, for an owner that opens the list itself, e.g. in a window of its own, and keeps its keys. The panel lights the option its owner says (`highlighted`), scrolls past its `max_h`, and with `uniform` makes only the rows of a long list in view.
- **SelectItem** has `checked`, for a switch among the options, and `element`, to add what's the app's own to its row.

## 0.38.2

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** whose owner lights its items doesn't take the focus when one of them is pressed either.

## 0.38.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** whose owner lights its items (`highlighted`) leaves the focus where it is as it opens, so a text box over it keeps its typing.

## 0.38.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** has `track_scroll`, so its owner can see and move where its list is scrolled.

## 0.37.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** keeps the size its owner gives it (it filled its window whatever it was given), and with a most height it's as tall as its items, up to that.
- **MenuPanel**'s lit item (`highlighted`) is scrolled into view when it changes, as a focused one is.

## 0.37.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** has `highlighted`, for a menu in a window that doesn't take the keyboard: its owner, which gets the keys, says which item is lit.
- **MenuItem** has `element`, to add what's the app's own to the row it draws (what the pointer over it does, what tests find it by).

## 0.36.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Segmented**, **Tabs** and the other tracks with a sliding box: one just drawn where its item is no longer asks for frames for the length of a slide.

## 0.36.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Segmented** has `fill`, to be as wide as what holds it, its options sharing the width evenly (a flyout's sort order).

## 0.35.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Segmented** has `focusable(false)`, for a toolbar whose own keys move between its controls: no option is a Tab stop, and a click chooses without taking the keyboard.
- **SegmentedItem** has `element`, to add what's the app's own to the option it draws (keys, a tooltip, a size of its own), and `debug_selector`.

## 0.34.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Checkbox**: a screen reader's click ticks it. It arrives as Enter, which a check box leaves alone, so it did nothing.

## 0.34.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Toggle** and **Checkbox** have `focusable(false)`, for a flyout over a list, which keeps its own keys: neither is a Tab stop, and a click leaves the keyboard where it was.
- **Toggle** and **Checkbox** have `element`, to add what's the app's own to the control they draw (keys, a name for assistive technology from what's around it), and `debug_selector`; tests find either by its id without one.

## 0.33.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Dialog** and the other modals leave the keyboard where a key put it before they first drew, rather than taking it into one that key already closed.
- **Dialog** and the other modals, closing, don't hand the keyboard back to something inside them, or around them, that their owner focused before they opened: that goes with them.

## 0.33.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Dialog** has `alert`, for a dialog that asks before something that can't be undone: screen readers read it as an alert dialog, as they do ConfirmDialog.

## 0.32.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Button**: each call of `element` adds to the ones before, where the last one replaced them.
- **Button**: one disabled while it has the keyboard keeps it, out of Tab's way, when it was given a `focus_handle`, rather than leaving nothing focused.

## 0.32.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Button** has `focusable(false)`, for a toolbar's buttons, which its own keys move between: it isn't a Tab stop, and a click leaves the keyboard where it was. A `focus_handle` given to a Button makes it a Tab stop too, as its own does.
- **Button** has `element`, to add what's the app's own to the element it draws (keys, a tooltip of its own, an accessibility hint), `description` for assistive technology, and `debug_selector`; tests find a Button by its id without one.
- **Button**'s `label` is its name for screen readers whatever it shows: text inside a Button isn't read on its own, so give the text there too.

## 0.31.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **MenuPanel** draws a menu's panel in place, with no trigger, for a menu in a window of its own (as a desktop app's menus are): the same items, keys and look as Menu's. Choosing an item or pressing Escape runs `on_close`.
- **DialogPanel** draws a dialog's card in place, with no page under it, for a dialog in a window of its own. Its close button and Escape run `on_close`.
- **Button** has `ButtonSize::Xs`, 24 px high, for buttons inside a row or a field, and an outline Button with `tone(ButtonTone::Negative)` is red.

## 0.30.1

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Skeleton**: a round one (`rounded_full()`) drew nothing, and a thin one had pointed ends.
- Moving the focus in one scrolling list no longer scrolls others.
- **Carousel**: a slide the keyboard focuses settles whole in view, where it could snap back to half cut off.
- A Button inside a `WindowControlArea::Max` counts as the maximize button again, so Windows 11 shows its snap layouts.
- The engine is at a new `rev`: change it in both lines.

## 0.30.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **The engine follows Zed's `main`**, 338 commits on from 0.3.0, and will keep up with it. An app names the new `rev` in both its `gpui` lines. What changed for apps is in [GPUI's release notes](https://github.com/r1nzai/gpui/tree/zen/release_notes/breaking); on Windows, `WindowOptions::window_bounds` now counts the window's frame, so use `Window::resize` for the size inside it.
- What the keyboard focuses is scrolled into view, as in a browser.
- **PressableExt**: `pressable("Play Halo", cx)` makes a box of your own (a cover, a tile) a button, with Zen's focus ring, Enter and Space, and its name for screen readers.
- **Dialog**: one in a view drawn after its button crashed a debug build with a screen reader on. The focus moves once the frame is drawn.
- Buttons inside a `WindowControlArea::Drag`, such as a Header used as the title bar, get their clicks without `occlude()`.
- On Windows, dragging a window no longer redraws it all the way, `zoom_window` restores a maximized one, and an app that drew a colour emoji no longer crashes as it quits.

## 0.29.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **Marquee::rich** makes a line of parts, some of them links (`MarqueePart::link`), e.g. a song's artists: each is underlined when pointed at and a Tab stop, moving or not. An always-moving Marquee starts by itself; it waited for something else to draw.
- **Menu** and **ContextMenu** have `items_with`: items made only while the menu is open, for one on every row of a long list.
- **ScrollArea** clips what scrolls to its rounded corners, and `stable_gutter` keeps the scrollbar's room when there's nothing to scroll. `rounded_clip` does the clipping for anything else.
- **Button**: its shine and edge light follow the corners it's given, e.g. `rounded_full()`.
- **Segmented** has `aria_label`, for one with its heading already beside it.

### Kotlin (not published yet)

- **Marquee** takes an AnnotatedString, so links work in it, moving or not.

## 0.28.0

For GPUI only: the web library is still 0.27.0.

### GPUI

- **ThemeSettings**: preset, hue, intensity, tint, contrast, glow and topography make every colour, exactly as on the web. `Theme::from_settings(settings, dark)` is the theme, and `Theme::settings` what made it. **ThemeToggle** keeps them when it switches between dark and light, where it went back to violet.
- **Icon::path** draws an SVG from the app's `AssetSource`, sized, coloured, turned and thickened as Zen's own are. **TabBarItem**, **CommandItem** and **IconOption** take any `Icon`.
- **Button** has `pressed`, for a button that's on or off.

## 0.27.0

### GPUI

- **Zen for GPUI**: every component in Rust, for desktop apps on Windows and Linux, built on [a fork of GPUI](https://github.com/r1nzai/gpui). It installs from GitHub: see [its page](https://zen.rinzai.dev/gpui/).

### Web and Kotlin

- **Combobox**: removing a chip puts focus back on the field, instead of losing it with the chip.
- **ColorPicker**, **ColorPanel** and **IconPicker** show which swatch or icon has keyboard focus. The web showed none; Kotlin, none on the chosen swatch.
- Popups (Popover, HoverCard, Tooltip, Select, Combobox, the pickers, NavigationMenu) have their own deeper shadow and soft glow, which the glass's shadow hid.
- **TableSelectCell** lights up with its row, hovered or selected. The web showed neither; Kotlin, only selected.

### Web

- **PopoverContent**, **TooltipContent** and Select's `listClassName` take a width class (`w-72`), which the popup's own width overrode. IconPicker's panel is 288px wide, as it says.
- **NumberField** at its `min` or `max` no longer looks disabled: only the button that can't go further fades. An InputGroup fades when its input is disabled, not any button in it.
- **Combobox**: Enter or Space on a chip's × removes it without opening the list. Moving to the first or last row by keyboard keeps the list's padding in view.
- An open field (Select, Combobox, the pickers) shows only its lit border: the hover border no longer adds to it. Nor on an **InputGroup** or **TimeField** focused under the pointer.
- **TableHeader** and **TableFooter**: a pinned first column blurs the headings and totals passing under it, instead of letting them show through.
- **Canvas**: outlines and resize handles are as thick as they should be at every scale. The outline is an element of its own, after each CanvasItem.
- **TableSelectHead** has the line under it that the other headings have.

## 0.26.3

### Web and Kotlin

- **useVirtualList** / **rememberVirtualList** take `offset`, what scrolls above the first row (a page header, when the list sits in the page's own scroll), as the column version already did. Without it, the window was counted from the top of the scrolling content. On Kotlin it comes before `overscan`; pass `overscan` by name. Their docs now say to key each row by its index, so a shifting window moves rows instead of rebuilding them.

## 0.26.2

### Web and Kotlin

- **ImageViewer** opens and closes as a music app's cover does: the picture fades in where it opens, growing from 3/4 size out of its bottom edge, as the page dims, and the page goes grey once it's in; closing, the page's colour is back at once while the picture shrinks away and fades. It no longer grows out of what opened it. Under a mouse the picture leans away from the pointer, up to 6° at its edges, as if pressed there (not on touch screens or with reduced motion). The page dims further (brightness 0.6 under the scrim), and Close is in the foreground colour, bold.

### Web

- **useModal** takes `{ grow: false }`, for a modal that doesn't grow out of what opened it.

## 0.26.1

### Web and Kotlin

- **ImageViewer** holds the picture's place with a muted square and a spinner while it loads, instead of the browser's broken-image icon and alt text. It takes `fallbackSrc`, shown if `src` can't be had (a smaller copy already at hand); with neither, the square stays.

### Web

- **ImageViewer** takes `referrerPolicy` for its `<img>`: `"no-referrer"` for image hosts that refuse a page's referrer.

## 0.26.0

### Web and Kotlin

- **ImageViewer**: a picture shown large over the page, as a music app opens album art. It's centred at its own size, at most 40rem (640dp) and inside the window, with Close under it, over the page dimmed and gone grey (not blurred). A click anywhere, Close or Escape closes it. It's a modal dialog named by the picture's `alt` (`contentDescription`): focus goes to Close and back to what opened it, and it grows out of that as a dialog does. `ImageViewer(open, onOpenChange, src, alt)` on the web; on Kotlin, `ImageViewer(open, onOpenChange, src, contentDescription)` loads through RemoteImage's caches, or takes a `painter`.

## 0.25.2

### Kotlin

- **Glass blur** costs almost nothing per panel on the desktop, iOS and the web build. Each blurred panel drew the whole page behind it again, every frame the page moved; Skia now blurs what's already on screen under the panel, as Chrome's backdrop-filter does, so nothing is drawn twice and glass needn't redraw while the page scrolls under it. The same Windows scene (a page scrolling under a Header and a full-height glass sidebar) went from 73 frames a second to 135, against 168 with no blur at all. It looks the same: the page, menus, dialogs and their fades differ from 0.25.1 by at most a few levels out of 255. Popups, menus, toasts, dialogs and sheets fade in a layer that starts from what's under them, so their glass frosts all the way through the fade. Android is as it was.

## 0.25.1

### Kotlin

- **Glass blur** (`backdropBlur`, `glass(blur = true)`, a Header, frosted Table cells) scrolls smoothly on the desktop. Each one blurred the whole page recorded behind it, many screens tall and growing as it scrolled, on every scroll frame; it now records only what's under it, and looks the same pixel for pixel. A page scrolling under a Header and a full-height glass sidebar went from 11 frames a second to 70 on Windows.

## 0.25.0

### Kotlin

- **SortableList** takes `listState`: with `itemHeight`, the scroll of its list, to open it somewhere (`rememberLazyListState(playing)`, a queue at the playing song) or read and scroll it from outside.

## 0.24.1

### Kotlin

- **RemoteImage** no longer crashes inside a layout that asks for intrinsic sizes (Tabs without a fixed width, IntrinsicSize rows and columns, and the other Zen parts that measure that way). It learnt its room with BoxWithConstraints, which can't be asked; it now answers with its content's size, the picture's or the placeholder's.

## 0.24.0

### Kotlin

- **loadRemoteImage**(url, width, height): a picture at a URL as a bitmap, outside composition (a notification's cover), decoded at that size, from RemoteImage's own memory and disk caches; null if it can't be had. On Android, Zen now takes the application's context at start-up (a provider in its manifest) for that disk cache.
- RemoteImage's memory cache can be used from any thread.
- **BackgroundMediaSession** with `service`: its docs say to start that service with startService, not startForegroundService.

## 0.23.0

### Kotlin

- **BackgroundMediaSession**, for a player in a service of the app's own:
    - `pausedTimeout`: paused, it stays in the foreground (without keeping the CPU and Wi-Fi up) that long before letting go, or until it's closed with `null`. So the service, its player and the lock-screen controls are still there after a while paused, where the system would stop them. The default stays 0, letting go at once.
    - `service`: the app's own service is the one in the foreground (declare it `android:foregroundServiceType="mediaPlayback"`), with no second service. The notification's buttons go to it, so after the process has gone a press starts it again; hand its `onStartCommand` intents to the new `handle(intent)`.
    - A foreground start the system refuses (from the background) is logged, and tried again on the next update while it plays.
- **RemoteImage** (and **Avatar**) decode a picture at the size it's drawn, not its own, and keep what they fetch on disk (the app's cache folder on Android, the user's on the desktop; on the web the browser's cache does), so a list scrolled back, or the app opened again, doesn't fetch it again.

## 0.22.0

### Web and Kotlin

- **CarouselPrevious** and **CarouselNext** aren't there at all when nothing scrolls (every slide in view), as CarouselDots already wasn't, so a row of controls beside a heading takes no room for them. While it scrolls they still fade out in place at either end.

### Web

- **ToastProvider**: once its toasts are going or gone, its area lets clicks through to the page under it.

### Kotlin

- **RemoteImage**: a picture at a URL, as `<img src>` shows one (the loader Avatar uses, now public), with `contentScale`, `alignment`, `filterQuality`, and `placeholder` and `fallback` slots. Recent pictures are kept, so a list scrolled back doesn't fetch them again.
- **BackgroundMediaSession** takes `icons` (MediaNotificationIcons): the notification's status-bar icon and, before Android 13, its buttons' icons.

## 0.21.5

### Kotlin

- **TabBar**: hidden by widening the window, it no longer leaves its height in the frame's tabBarHeight, which lifted a PlayerBar (and toasts, and the page's end padding) by it. **PlayerBar** likewise clears playerBarHeight for good when it goes.
- **SideNavLink** takes `contentPadding` (12 across and 6 down by default), as the web's sets its padding with `className`: 6.dp all round fits a cover in a narrow rail.

## 0.21.4

### Kotlin

- **Idle CPU**: a page with a Backdrop or a Table no longer redraws itself every frame. The glass's backdrop capture and a Table's sticky cells invalidated their own drawing, so a still window drew as fast as it could: 1,300 to 2,400 frames a second on Windows (over a full CPU core), and every frame on Android. Idle now, only the aurora's drift draws, about 18 frames a second at under 5% of a core.
- **Backdrop**'s pointer light and a playing **SeekBar** ask for frames only while they move: the light until it reaches the pointer, the thumb once it has moved a quarter of a pixel.

## 0.21.3

### Kotlin

- **Backdrop** on desktop: no dark smudges or dotted streaks over the page and under glass. The dot grid was drawn as one path of every dot, used as a clip, which desktop GPUs broke up; it's now drawn as round points, and looks the same.

## 0.21.2

### Fixes

- **Toast**: a toast with only a title has it level with the icon, not above it with empty space under it, and the close button is level with the icon on every toast.

### Kotlin

- **Toast**: the timer bar is clipped to the card's rounded corners, as on the web.
- **Tabs** given a height (fillMaxSize, weight) fill what the TabList leaves with the panel, as a `flex-1` panel does: a list can scroll inside it.
- **TextStyles**: `xl6` to `xl9` (text-6xl to text-9xl: 60, 72, 96 and 128, each its own line height).

## 0.21.1

### Kotlin

- **PlayerBar**: `modifier` sizes and places the glass itself, as `className` does the web's bar, so `padding(start = x, bottom = 12.dp).width(w)` floats it as a card. Beside a narrowed bar the page shows and takes presses (before, the glass spanned the window and covered a sidebar's foot). New `sides` puts its border and glow edge all round (Sides.All) for a floating card. Its playerBarHeight includes the gap `modifier` leaves below it.

## 0.21.0

### Kotlin

- **TabBar** and **PlayerBar** stay under the keyboard, as 0.19 said they did: they kept clear of it as of the navigation bar, so they rode on top of it.
- **Input** and **InputGroupInput**: `InputType.Password` (type=password): shown as dots, a password keyboard with no autocorrect, and no copying. `autoComplete` (a ContentType: Password, NewPassword, EmailAddress…) says what a field holds, for password managers and autofill to fill it, as `autoComplete` does on the web.
- **Fixed** parts (a Header, a PlayerBar, a TabBar, your own `Fixed`) stack in the order they're declared, as fixed elements do in the DOM, not the order they first show. A PlayerBar that appears once something plays stays under a full-screen `Fixed` declared after it, and taps there reach the `Fixed`.

## 0.20.1

### Fixes

- **SeekBar**'s focus ring reads its own named group (`group/seek`). Its bare `group-has-[input:focus-visible]` became `.group:has(input:focus-visible) *` in every app whose Tailwind scans Zen, so Chrome re-checked every `.group` on each DOM change, used or not: a Tree's or SortableTree's rows made scrolling a virtual list about 2.5× slower.
- **Table**, **CodeBlock**, **Carousel**, **Combobox**, **DatePicker** and **Toast** read named groups too. A bare `group-hover:` or `group-data-*:` answered to any `.group` above it, the app's as well: a Table inside an app's hovered `group` card lit every row. TableRow keeps its plain `group` class for your own cells' `group-hover:`.
- **Pills** and underline **Tabs**: the look the active item wears before the indicator is measured is tied to the track (`.zen__pills`, `.zen__underline-tabs`), not checked against every element's parent. It halves style work in a long list with selected rows.
- Tests keep bare group variants and subject-less `:has()` out of Zen.

## 0.20.0

### Breaking changes

- **`parseMoney`** and **`parseMoneyInput`** take the locale, as `formatAmount` does: `parseMoneyInput(text, currency, locale)`. They read the locale's digits, decimal separator and grouping, so what `formatAmount` writes reads back as the same amount. `'en-US'` reads text as they did before.
- **`Repeat`** has an optional `weekStartsOn`: weekly rules count their weeks from it (Sunday when it's missing, as before). **RepeatPicker** writes its week start into the weekly rules it gives, and **`describeRepeat`** lists the days in that week's order ("Mon, Sun" in en-GB).
- **`DateString`**, **`Month`** and **`TimeString`** are template-literal types (`` `${number}-${number}-${number}` ``, `` `${number}-${number}` ``, `` `${number}:${number}` ``), not `string`: state that holds one is typed `useState<DateString | null>`. Text from elsewhere goes through the new **`parseDate`**, **`parseDateRange`**, **`parseMonth`** and **`parseTime`**, which give null for a date, month or time that isn't one.
- The date and month helpers (`formatDate`, `addDays`, `dayOfWeek`, `daysInMonth`, `monthIndex`, `formatMonth`, `nextOccurrences`…) throw a `RangeError` for a date or month that isn't one (`"2026-02-31"`), instead of rolling it over to another day. They take dates written without their 0s (`"2026-9-3"`) and give dates back in full. New: **`toDate`**, **`toMonth`** and **`monthOf`**.
- **CodeInput**'s `allowed` is a predicate on one character, `(char: string) => boolean`, not a RegExp. The default keeps digits and keeps the numeric keyboard; any other `allowed` gets the text keyboard.
- **MoneyInput** throws a `RangeError` naming the prop when `currency` isn't an ISO 4217 code; `"usd"` is read as `"USD"`.
- **MoneyInput**'s `onValueChange` reports every keystroke (null while the text isn't an amount, as `live` did), and the new **`onValueCommit`** gives each finished edit, on blur or Enter. `live` is gone. Escape goes back to the amount from before the edit, and reports it. An editor that saved and closed on `onValueChange` (in an EditableCell) moves to `onValueCommit`. `useMoneyInput` no longer returns `setText`.
- **`RateTable`**'s and **`ForeignAmount`**'s `date` is a `DateString`. **MoneyInput** checks what `loadRates` gives with `isRateTable`: a table that isn't one is "couldn't get the rate".
- **Dialog**'s `onOpenChange` is required, as in Kotlin: without it, its close button, Escape and the backdrop did nothing.
- **ConfirmDialog**'s `onConfirm` may return a promise, and is typed `() => void | Promise<unknown>`: the confirm button spins and the dialog stays until it settles, closing when it fulfils and staying open for another try when it rejects. A function that returned something else (`() => deleting && remove(deleting)`) needs braces.
- **`useMediaPlayer`**'s `play()` no longer rejects. A play the browser won't start without a tap first (the autoplay rule) sets the new **`blocked`** until it plays; show a play button for it.
- **Combobox** needs `itemKey` and `itemText` for items other than strings, numbers and `{ key, text }`: without them, `[{ id, name }]` showed blank options and threw on typing. Strings and numbers read as themselves, as in Kotlin.
- **Select** is a select-only combobox, as in the ARIA Authoring Practices: its trigger is `role="combobox"` and keeps focus while the list is open, pointing at the active option with `aria-activedescendant` (the listbox no longer takes focus). Closed, ArrowDown, ArrowUp, Alt+ArrowDown, Enter and Space open it, Home and End open it on the first or last option, and typing opens it on the match; open, Enter, Space, Tab and Alt+ArrowUp choose and Escape closes. Tests that found its trigger as a `button` find a `combobox`.
- **DatePicker**, **DateRangePicker** and **MonthPicker**'s triggers are comboboxes with a dialog popup (`aria-haspopup="dialog"`), as APG's date picker, and ArrowDown opens them. They're still `<button>`s, so focus, `disabled` and keys are a button's.
- **ColorPicker** and **ColorPanel** start empty, not black: `value` and `defaultValue` take null for no colour, and a value that isn't a colour reads as none. ColorPicker shows its new `placeholder` ("Pick a colour") by an empty swatch and submits "" until a colour is picked. Pass `defaultValue="#000000"` to start on black.
- **FilterChip**'s × is named after the chip, "Remove Amount: $50–$500", when its content is plain text; content that isn't text needs `removeLabel`. `FilterChipProps` is a type, not an interface.

- **One rule for the week's first day.** Components (Calendar, DatePicker, CalendarHeatmap, RepeatPicker) start weeks on the locale's first day unless given `weekStartsOn`. Data that has no locale names its own: a **`Repeat`** counts its weeks from its `weekStartsOn`, Sunday when it names none, and **`describeRepeat`** now lists its days in that same week's order (before, in the locale's). **`commonRanges(today, weekStartsOn)`** requires the week start, which had defaulted to Monday: pass `weekStart(locale)`. New: **`weekdayPlace(day, first)`** and **`weekdayOrder(first)`**.

- **Slider** and **RangeSlider** take `size: 'sm' | 'default'`, named as a field's sizes; `'md'` is now `'default'`.
- **Collapse** takes `items` of any shape, with `itemKey` for those other than strings and numbers, and `children(item, index)`; `data` is gone (it was a second list kept beside `items`).
- **TextArea** and **TextAreaProps**, the old names of Textarea, are gone.
- **One row type for both trees.** **`flattenTree`** flattens any tree, `flattenTree(items, { getKey, getChildren, isExpanded })` (items with `id` and `children` need no readers), and gives the same **`TreeRowData`** rows Tree uses: `key`, `depth`, `parentKey`, `hasChildren`, `expanded`, `position` and `siblings`. A SortableTree's rows are these: `row.id` is `row.key`, `row.parentId` is `row.parentKey`, and `flattenTree(tree, open)` is `flattenTree(tree, { isExpanded: open })`. `SortableRow` is gone.
- Label props that only repeated LocaleProvider's words are gone: Keypad's `deleteLabel`, LoadMore's `loadingLabel`, Dialog's `closeLabel`, FilterBar's `clearLabel` and SelectionBar's `clearLabel`. Give LocaleProvider your words instead. Labels that carry something of the instance stay: a picker's `clearLabel` ("No end"), `removeLabel`, ConfirmDialog's `confirmLabel` and `cancelLabel`.

### Added to existing components

- **`required`** on **Select**, **Combobox**, **DatePicker**, **DateRangePicker**, **MonthPicker**, **TimeField** and **TagInput**: the form won't submit while it has no value, and the browser points at the control, as for a native required field. All but TimeField also say they're required (`aria-required`).
- **Menu** takes `open` and `defaultOpen`, as Popover does.
- **Segmented** and **RadioCards** take `disabled`, and a `value` of null for none chosen yet, as RadioGroup does; RadioCards' `label` takes any content.
- **Badge** has `tone="positive"`, in the accent, as StatusPill and Card have.
- **`useVirtualColumns`** windows columns that all have the same width, as `useVirtualList` windows rows, and can share its scroller: only the columns in view (plus `overscan`) are rendered, with `paddingStart` and `paddingEnd` for the rest. `offset` allows for what comes before them (a sticky first column), `keep` holds one out of view (a cell being edited), and right-to-left scrolling reads the same. **TableSpacerCell** stands in for the columns either side, in every row; give the cells `aria-colindex` and the Table `aria-colcount`. The Tree Table's Planner spans ten years with both.

### Fixes

- **Dates, months and money** are written with Intl formatters built once for each locale and options, not on every call: `formatDate` is about 20× faster, and a Calendar no longer builds dozens of them on every hover.
- **InputGroup** and **TimeField**, disabled, fade to half as every other field does, instead of filling grey.
- **Field** names a **RadioGroup**, **RadioCards**, **Segmented** or **ToggleGroup** in it (through `aria-labelledby`, as a label can't name a group) and links its hint and error; the radio groups are marked invalid with the error. New: **`useFieldGroupProps`**, for your own groups. **Segmented**'s other props (`id`, `aria-*`, `data-*`) go on its radiogroup, not its wrapper; `className` stays on the wrapper.
- **Backdrop**: two on a page share one pointer light, instead of doubling its work, and the one left keeps it lit when the other goes. Each frame measures only the glowing edges in or near the view, not every one on the page.
- **MonthPicker** without a value opens on the reader's year, not UTC's (it was a year off around New Year). MonthPicker's and Calendar's month grids work for years before 1000.
- **ComboboxEmpty** shows whenever the list has nothing, before anything is typed too: a Combobox whose items come from a server no longer opens on a blank panel.
- **Field**'s error turns every control in it red, as InputGroup's `invalid` already did: Input, Textarea, Select, Combobox, the date, month and time pickers, TagInput and InputGroup, with a red halo while focused or open.
- **MoneyInput** keeps the amount it shows, in every locale. Before, it read its own text as English: with a decimal comma (French, German, Spanish and most of Europe), €1.50 showed as 1,50 and was saved as €150.00 when the field was only focused and left. A minus written − (Finnish, Swedish, Norwegian) was dropped, and Swiss apostrophe grouping and Arabic, Persian or Devanagari digits weren't taken at all.
- **formatMoney** and **formatAmount** write amounts past 7×10^15 minor units (about $70 trillion) exactly. Before, the last digit could change.
- **Dates before 1970** have the right weekday: Calendar, CalendarHeatmap, RepeatPicker and `nextOccurrences` were a weekday off or failed for them. Years 0 to 99 are themselves, not 1900 to 1999. Without the browser's week data, the first day of the week now agrees with CLDR for every region (the UAE, China, Iceland and the Maldives were wrong).
- **Weekly repeats** count weeks from the week's first day: "every 2 weeks on Mon and Sun" from a Monday in a Monday-first locale includes that week's Sunday.
- **Calendar**: arrow keys from a day of the next or previous month move from that day; keys held with Alt, Ctrl or ⌘ are the browser's. A Calendar with no `value` hydrates when the server's day isn't the reader's: until then it shows the month's outline.
- **`cx`** keeps classes that set other properties: `text-shadow-*` with a text colour, `inset-shadow-*` and `inset-ring-*` with `inset-*`, `bg-blend-*`, `bg-size-*` and `bg-position-*` with a background colour, `stroke-[1.5]` (a width) with a stroke colour, and the rest of Tailwind 4.3's newer families. Arbitrary values are read as Tailwind reads them.
- **NumberField** with `style: 'percent'` gives 0.333 for 33.3%, not 0.33299999999999996. ↑ and ↓ from a value between steps go to the next step (2.5 → 3), as a native input does.
- **AnimatedNumber** ends on the exact value, not a rounded one. **ProgressRing** shows an empty ring for NaN (e.g. 0 of 0) instead of crashing. **Meter** reports no value below 0.
- **`convertMinor`** rounds halves away from zero, so a refund converts to exactly the negative of the charge.
- **AllocationBar**, **DonutChart** and **Chart**'s default number format write numbers in the LocaleProvider's locale (DonutChart takes a `locale` too).
- **Select** and **Menu** typeahead: the same letter again moves to the next option starting with it, and a space while typing is part of the search ("united k"), as in a native select.
- **CommandPalette** search and **Combobox**'s default filter ignore case and accents by the locale's rules: "istanbul" finds İstanbul, "cafe" finds Café.
- **Toolbar**, **ToggleGroup**, **Menubar**, **Tabs**, **SeekBar**, submenus and **TimeField** leave keys held with Alt, Ctrl or ⌘ to the browser (Back, Forward, print, switching tabs).
- **CodeInput** keeps every digit of a code pasted with a separator ("123-456").
- **RangeSlider** commits only when the value changed (tabbing through no longer does), and thumbs that have met can be dragged apart either way.
- **TimeField** shows a value set from outside, or a form reset, after a part was cleared.
- **TagInput** keeps text that `validate` refuses, to be put right.
- **Table** sorting descending keeps rows that tie in their order. **Tree** groups opened or closed in quick succession all finish.
- Controls that take part in a form go back to their first value when it resets, with or without a `name`.
- **Calendar**, **DatePicker**, **DateRangePicker**, **MonthPicker**, **TimeField**, **CalendarHeatmap** and **RepeatPicker** read a date, month or time written without its 0s (`"2026-9-3"`, `"2026-9"`, `"9:30"`) as the one it looks like, and one that isn't real (`"2026-02-31"`) as none, rather than the 3rd of March or a blank grid.
- **NumberField** takes nothing from text that isn't a number ("5-3", "1e3", "12.3.4", "1,234.5" in German): the value stays as it was and the text goes back to it on leaving. Before, it read the digits it could find. A `step` of 0 or less steps by 1; a `step` too small to write without an exponent (1e-7) steps; `max` below `min` is `min`, as in a native range.
- **CodeInput** and **RepeatPicker** take digits from any script (Arabic-Indic, Persian, Devanagari, full-width) as ASCII digits; TimeField and MoneyInput read them through the same helper.
- **LocaleProvider** and `useLocale` read a locale as Intl does: `"en_US"` is `en-US`, `"EN-us"` is `en-US`, and a tag Intl can't read is `en-US` instead of an exception at the first format.
- **ThemeToggle**'s wave reports a theme change that throws once, rather than again as an unhandled rejection.
- **MoneyInput** takes loaded rates that aren't rates (a rate of 0 or a string, a date that isn't one, no rates) as none and says so, instead of crashing or converting at a nonsense rate. The rate's day is written as the locale writes a day.
- **Sparkline** leaves a gap for a value that isn't a number, as Chart does, instead of an `NaN` path; **Meter** takes NaN as none, as ProgressRing does.
- **ColorPicker** and **ColorPanel** read their value once, as they keep it: `"#FF000080"` without `alpha` is `#ff0000` in the trigger, the hex field and the form value alike.
- **LoadMore**, **ConfirmDialog**, **FilterBar**, **FilterChip** and **TableHead** call `onLoadMore`, `onConfirm`, `onClear`, `onRemove` and `onSort` with nothing, not the click event.
- **LoadMore** has `failed`: after a load fails it says so and waits for Try again, instead of asking again in a tight loop while it's in view. New messages `loadMoreFailed` and `tryAgain`.
- **`useToast`**'s toast takes its id back: `toast.update(id, title, options)` says something else on it, its countdown starting afresh ("Uploading…", then "Uploaded"), and `toast.dismiss(id)` takes it away. The new **`Toaster`** type is what `useToast` returns.
- **MediaSession**'s play from the lock screen or headset no longer leaves an unhandled rejection when the browser refuses it.
- **`useMediaSession`** in more than one place: the one that came last shows on the lock screen, and when it goes the one before shows again. Before, any of them going cleared the page's controls while another still played.
- **Combobox** has `onQueryChange`: it says what's typed in the search, for items searched on a server (give `filter={() => true}` to show them as they come, and say it's searching in ComboboxEmpty).
- **FileDrop** has `onReject`: it gets the files it doesn't take (those `accept` refuses, and those past the first without `multiple`), which before went without a word.
- **FilterBar** and **TagInput**: a × (or Clear all) that has focus hands it to the × now in its place, else the one before, else what follows the bar (TagInput: the field), instead of losing it to the page.

### Kotlin

- **Toast**: the first toast shows whole. Before, it could show as a line at the bottom of the window.
- **ComboboxEmpty** shows whenever the list has nothing, as on the web.
- **Field**'s error turns every control in it red, as on the web; before, only Input took it.
- **ColorPicker** and **ColorPanel** take a `String?` value, null for no colour: the picker shows `placeholder` ("Pick a colour") by an empty swatch instead of black, as on the web.
- **`parseMoney`** and **`parseMoneyInput`** take the locale, and **MoneyInput** keeps the amount it shows in every locale, as on the web. **formatMoney** and **formatAmount** write amounts past 7×10^15 minor units exactly, except on iOS, whose number formatter rounds them as a double.
- **`Repeat`** has `weekStartsOn`, and **`search`** takes a `locale`, as on the web.
- The same fixes as the web, where Kotlin had the fault: weekly repeats, the week-start fallback (wasm), Calendar keys, NumberField, ProgressRing, Meter, `convertMinor`, Chart and DonutChart locale, typeahead, search, modifier keys, RangeSlider, TimeField, TagInput, Table sorting and Tree.
- **`parseDate`**, **`parseDateRange`**, **`parseMonth`**, **`parseTime`**, **`toDate`**, **`toMonth`** and **`monthOf`**, and the components reading their dates, months and times with them, as on the web. The date helpers throw `IllegalArgumentException` for a date that isn't one (`"Not a date: \"2026-02-31\""`); **`formatTime`** for a time that isn't one.
- **NumberField** reads text strictly, and sanitises `step`, `largeStep` and `max`, as on the web. **MoneyInput** checks loaded rates with the new **`isRateTable`**. **Meter** no longer throws for NaN, and **Sparkline** leaves a gap for it. **ColorPicker** reads its value once. **LoadMore** has `failed`. **CodeInput** and **RepeatPicker** take digits from any script. **MoneyInput** reads its currency code once, in any case, and fails naming the parameter for one that isn't a code.
- The week-start rule, `commonRanges(today, weekStartsOn)`, `weekdayPlace` and `weekdayOrder`, as on the web.
- **Accordion** and **ToggleGroup** take `value` and `onValueChange`, as Tabs does, besides a state. **Segmented** and **RadioCards** take `enabled`. **BadgeTone.Positive**. **SliderSize.Md** is **SliderSize.Default**. A disabled InputGroup or TimeField fades as every field does. The label parameters dropped on the web are dropped here too.
- **Field** names a RadioGroup, RadioCards, Segmented or ToggleGroup in it, and gives it its error, as on the web.
- **DatePicker**, **DateRangePicker** and **MonthPicker** are dropdown lists (`Role.DropdownList`, as Select is) that ArrowDown opens, and they, Select and ColorPicker say whether they're open (the expand and collapse actions). **Select** keeps focus on the field while open and takes its keys there, as on the web. Compose has no required state: `required` stays a web prop.
- **`flattenTree(items, key, children, isExpanded)`** gives Tree's `TreeRowData` rows for any tree, and a SortableTree's `flattenTree(nodes)` gives the same rows, as on the web: `row.id` is `row.key`, `row.parentId` is `row.parentKey`. `SortableRow` is gone.
- **Input** takes `readOnly` and `invalid`, as on the web.
- **`rememberTableSort`** sorts by the comparators it was last given, not those of its first composition.
- **ConfirmDialog**'s `onConfirm` is a `suspend` function, waited for as on the web.
- **Toaster** has `update(id, …)` and `dismiss(id)`, as on the web.
- **MoneyInput** reports every keystroke and has `onValueCommit`, as on the web; `live` is gone, and `MoneyInputState.text` is read-only.
- A disabled or busy **Button** (and every control built the same way) is still a button to a screen reader, said to be off. Before, it was bare text.
- **MediaPlayer** has `blocked`, as on the web: on wasm a play the browser refuses no longer shows as playing.
- **Combobox** has `onQueryChange`, as on the web, and its open list follows items that change.
- **FileDrop** has `onReject`, as on the web.
- **FilterChip(text, onRemove)** names its × "Remove <text>"; the overload taking content requires `removeLabel`. **FilterBar** and **TagInput** hand focus on from a removed ×, as on the web, and a chip fading out is inert. **ControlState** has `focused`.
- **MediaSession** in more than one place shows the one composed last, and the one before again when it goes, on every platform (BackgroundMediaSession too). Before, any of them going cleared the app's now playing (on Android, its notification and playback service) while another still played.
- **`rememberVirtualColumns`** and **TableSpacerCell**, as on the web; **TableContainer** takes its sideways scroll as `horizontalScroll`, to window columns by.
- **BackgroundMediaSession** (Android): the MediaSession for a Service that owns the player, so the music outlives the activity (swiped away from recents, or destroyed in the background). It takes the same `MediaSessionPlayer`, runs the same playback service while it plays, and is closed when the player goes.

## 0.19.0

Zen's parts now work with the platform and with each other with no code in the app: on phones especially, nothing needs working around.

### Changed

- **Toasts** sit above a TabBar and a PlayerBar on their own, on phones and wide screens. Before, they showed under the bars unless the app lifted them with `offset`; an app that did should drop that `offset` (it's now the gap above the bars).
- **Dialog** keeps clear of the status bar, the home indicator and the notch where the page runs under them (`viewport-fit=cover`): a centred dialog stays inside them, and a sheet's content clears the edge it's on.
- **Dialog** on a touch screen opens with focus on the dialog, not its first field, so the keyboard doesn't come up over it unasked; give it `initialFocus` to start typing at once.

### Kotlin

- **Back** on Android closes the topmost popup (a Select's list, a menu), else the topmost dialog, as Escape does and as Chrome's back does for a page's. It reaches the app only when nothing is open.
- **The keyboard**: the page shortens above it, so a focused field scrolls into view; dialogs and sheets sit above it. The TabBar stays under it.
- **Dialog** keeps clear of the status bar, the navigation bar and the cutout.
- **Toasts** sit above a TabBar and a PlayerBar on their own. `ToastProvider` takes `offset` (16dp), the gap above them, as on the web.
- **MediaSession** keeps the app playing in the background and with the screen off: on Android it runs a media playback service while something plays (declared by Zen; no setup in the app), holding the CPU and Wi-Fi awake. It takes any player that implements `MediaSessionPlayer` (a video's, a web view's), as the web's takes your own player.
- **Avatar** takes `src`, a URL it loads as `<img src>` does, showing the initial if it can't be had. On Android the app needs the `INTERNET` permission, as for any network access.
- **Input** and **InputGroupInput** take `onSubmit`, run by Enter and the keyboard's Go or Search key, as submitting a form on the web. `InputType.Url` and `InputType.Email` give a phone's keyboard / and .com, or @.
- **RadioCard** takes `contentPadding`; `PaddingValues()` lets a picture fill the card, as `className="p-0"` on the web.
- **Dialog** on a touch screen opens with focus on the dialog, as on the web.

## 0.18.0

### Added to existing components

- **Backdrop**: `--glow-trail`, how far its pointer light trails the pointer, set once for every surface it lights (`0ms` by default: it follows exactly). Given a trail, the light glides behind the pointer like one physical light, without overshooting. When the pointer leaves, the lit borders fade out where they are and come back where it returns (400ms).
- **Motion tokens**: `--ease-spring`, `--ease-spring-pop` and `--ease-spring-stack` with their `--duration-spring*`: Zen's three springs as CSS easings, for timing your own transitions like Zen's.

### Changed

- **Popups** (Popover, Menu, Select, DatePicker, HoverCard and every other anchored popup) grow out of the edge facing their trigger as they open, on a spring that lands without bouncing, and shut quickly back toward it. A popup that changes size while open (a list filtering, a month with another week) eases to its new size instead of jumping. In a popover or picker the rows drop in one after another; menus and lists, opened all day, come in whole. Tooltips fade, their gap widening.
- **NavigationMenu** has one panel: moving from label to label, it moves to the new label and eases to its size as the old links fade and drift back and the new ones slide in from the side it moves to. Focus stays where it was, rather than returning to the label you moved away from.
- **Tabs**, **Pills**, **Segmented**: the indicator travels to the chosen item on a spring, its near edge first and its far edge catching up, so it stretches across.
- **Chip**, **RadioCards**, **Segmented**, **TabBar** and **ToggleGroup** press in slightly while held (to 97%), as Button does.
- **Sheets** (a Dialog sheet, a Menu with `sheet`): a swipe of 80px or a flick closes one, the same reach on any screen, and pulled past where it rests it stretches with resistance.

### Fixes

- **Tree** rows: closing a group shrinks every row under it, its children's too. Before, only its own rows moved, and deeper rows stayed full size until they vanished.
- **Chart**: past the middle the tooltip changes sides at once, instead of sweeping across from the other side.
- **Canvas**: a selection's handles sit on its border and are easier to grab, more so with a finger.
- **Sparkline** shrinks in a narrow row instead of being cut off.
- **Toast** keeps its tone's border and glow on the glass.
- **CodeBlock** can be scrolled from the keyboard when its code overflows only once its font has loaded.
- **Menu** submenus, and any popup opened from inside a menu or dialog, open at their trigger in Safari on a scrolled page. Before, Safari moved them by the page's scroll, often off screen.
- **Button** `variant="link"` takes the size of the text around it, as it was meant to (and as in Kotlin). Before, it was always 14px: a link in 16px text is now 16px. Give it `text-sm` to keep it small.

## 0.17.0

### Added to existing components

- **Slider**, **RangeSlider**: `size="sm"`, a thin track and a small thumb for a compact control such as a player's volume. Same colours, glow and focus ring; the slider stays 20px tall, so it's as easy to grab.

## 0.16.0

### Added to existing components

- **MenuContent**: `sheet` makes the menu a bottom sheet on phones (below `md`), as music apps show a song's menu: across the bottom of the screen over a scrim, with a grip, swiped down or tapped outside to close. Its submenus slide in over it, with a row at the top that goes back (the arrow back and Escape still do), and open only when chosen, not on hover. Wider screens keep the popover.
- **SortableList**: works with a virtualized list. Give it `itemHeight` and render only the rows in view (from `useVirtualList`), each at its place in `value`; a drag works from `value`, not the rows on screen, and rows that come into view as it scrolls the list take their places. `onLiftedChange` says which item is picked up (by its handle or from the keyboard), to keep its row rendered. An item moved with the keyboard is scrolled into view.
- **useVirtualList**: `keep` renders a row even when it's out of view, such as the one being dragged, with the rows between.
- **SeekBar**: `times="below"` puts the time played and the length under the ends of the bar, as on a phone's Now Playing screen.
- **TooltipContent**: `side="beside"` puts the tooltip after its trigger (before it if there's no room) instead of below, centred on it, as for the icons of a collapsed sidebar, where a tooltip below would cover the next icon. `align` lines up its top or bottom with the trigger's instead.
- **Anchored popups** (`anchoredStyle`): beside the trigger, `align` now chooses top (start, as before), middle (center) or bottom (end).

### Fixes

- **ToastProvider**: once its toasts were gone, the empty toast area kept its last height (the height it was given went negative, which browsers ignore) and caught clicks meant for what was under it, such as a player bar's controls. It now shrinks to nothing.

## 0.15.0

### New components

- **PlayerBar**: what's playing, in a glass bar along the bottom of the screen, laid out as you like. On phones it sits on the TabBar beside it.
- **SeekBar**: where playback is, filled to the time played and shaded on to what's loaded, between the time played and the length. Pass `playing` and it glides between the player's time updates, moved by the browser's compositor rather than per-frame renders. Dragging doesn't interrupt playback; letting go seeks; the arrow keys seek 5 seconds.
- **Marquee**: one line of text cut off with an ellipsis that scrolls to show the rest: on hover or keyboard focus of itself or of its `data-zen-marquee-host` (a row, a tile), or always (`trigger="always"`, for what's playing). Only text that doesn't fit moves, at the same speed whatever its length, with fades at the edges. Stays an ellipsis for reduced motion; the accessible name is the text.
- **useMediaPlayer**: drives your own `<audio>` or `<video>` (`const [ref, player] = useMediaPlayer()`, then `<audio ref={ref} />`) and keeps its state: playing, waiting, time, duration, buffered, volume. With `play`, `pause`, `toggle`, `seek`, `setVolume` and `setMuted`.
- **useMediaSession**: puts what's playing on the lock screen and the OS media controls (title, artist, cover, position), and lets play, pause, seek, previous, next and the media keys control your player.
- **formatDuration**: seconds as a clock reads them (3:07, 1:02:07).

### Renamed

- **TextArea** is now **Textarea** (and `TextAreaProps` is `TextareaProps`), like the element. The old names still work, marked deprecated, until the next breaking release.

### Added to existing components

- **TabBar**: its height is kept in `--zen-tab-bar-height` on its parent (0px while hidden), for a PlayerBar to sit on and the page to pad its end by. PlayerBar keeps `--zen-player-bar-height` the same way.
- **Segmented**, **RadioCards**: `label` is optional. Without it, name the group with `aria-label` or `aria-labelledby`, as on RadioGroup.
- **Slider**: `step="any"` for no snapping.

### Fixes

- **SegmentedItem**: an icon and its text sit side by side; they stacked.
- **Popover, Menu, Select and every anchored popup**: with no room below the trigger, a centred popup wider than its trigger stayed below it, off screen (Chrome) or over the trigger (Firefox), instead of flipping above. It flips now, and a popup lined up with an edge also switches edges when there's no room beside it.
- **Carousel**: where the slides don't fill the view evenly, Next stopped short of the end, the last slide cut off. The end is now the last stop, with its own dot.
- **TabBarItem**, **MenuItem**: with `asChild`, `icon` was dropped; it now goes ahead of your link's content, also when that content is a render function (a NavLink's).

### Docs

- The docs ship in the package as markdown, for AI agents: `node_modules/@rinzai/zen/dist/docs` has a page per component with every example's source, and the CHANGELOG is included. The site serves the same pages at `/docs/<component>.md`, with `/llms.txt` and `/llms-full.txt`.
- Props tables cover parts kept outside a package's `index.tsx`, such as SortableTree, SortableItem, DonutChart and the table's selection and swipe parts.
- The package's markdown pages have the props tables too, the same as the site's. Their README and `llms.txt` carry the README's guide: setup, the props every component takes, values and forms, languages, theming, overlays and browser support. The README now says Zen exports no icons.

## 0.14.0

### Added to existing components

- **NumberField**: `onValueChange` gets a second argument saying how the number changed: `{ reason: 'step', delta }` for − +, ↑↓ and Page Up/Down, `'input'` for typing, `'limit'` for Home and End. `onValueCommit` fires once per finished change: each step, and what's typed on Enter or on leaving the field. So a step can be sent on as a step to whatever keeps the number (see Number Field → Steps).

## 0.13.0

Since 0.12.0. This release renames things. Every breaking change is listed first, with what to change.

### Breaking changes

#### Callbacks are named for what they change

| Before                                             | After                                                                                                                                                                                                                                                                       |
| -------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `onChange`                                         | `onValueChange` on Select, Segmented, RadioGroup, RadioCards, Calendar, DatePicker, DateRangePicker, MonthPicker, MoneyInput, ColorPicker, ColorPanel, IconPicker, RepeatPicker and SortableList (Combobox, Keypad, Slider, RangeSlider, TagInput and Tabs already used it) |
| `onChange(checked)` on Checkbox, Toggle            | `onCheckedChange(checked)`; `onChange` is the native event again                                                                                                                                                                                                            |
| Canvas `onChange` / `onChangeEnd` / `onSelect`     | `onItemsChange` / `onItemsChangeEnd` / `onSelectedChange`                                                                                                                                                                                                                   |
| CalendarHeatmap `onSelect`                         | `onSelectedChange`                                                                                                                                                                                                                                                          |
| DatePicker, DateRangePicker, MonthPicker `onClear` | `clearable`; clearing calls `onValueChange(null)`                                                                                                                                                                                                                           |

`value` is optional wherever it was required. Leave it out and pass `defaultValue` to let the control keep its own.

#### One tone scale: `default`, `positive`, `negative`

| Before                                                          | After                                      |
| --------------------------------------------------------------- | ------------------------------------------ |
| `destructive` (Button, Badge, ChartReference, TableSwipeAction) | `tone="negative"`                          |
| `danger` (Meter), `error` (Toast, FormMessage)                  | `negative`                                 |
| `success`                                                       | `positive`                                 |
| `info` (Toast, FormMessage), `primary` (Sparkline)              | `default`                                  |
| MenuItem, ConfirmDialog `destructive`                           | `tone="negative"`                          |
| Button `variant="destructive"`                                  | `tone="negative"` (on the default variant) |
| Button `variant="icon"`                                         | `variant="ghost"` with an icon size        |

#### Sizes

- Icon buttons line up with fields and buttons of the same size: `icon-sm` is 32px, `icon` is 40px (was 36), `icon-lg` is 44px. The old 24px `icon-sm` is now `icon-xs`.
- ThemeToggle is 40px.
- Input's `size` is `"sm" | "lg"` (Button's heights). It no longer passes through the native `size` attribute.

#### Right to left

- Table: `sticky="left"` is `sticky="start"`.
- TableContainer's `data-under-left` attribute is `data-under-start`.
- The `.zen__sticky-left` class is `.zen__sticky-start`.
- Spacing, corners and positions use logical sides, so a class you override may now be `ps-*`/`pe-*`/`start-*`/`end-*`/`text-start` rather than `pl-*`/`left-*`/`text-left`.

#### Forms

- MoneyInput with `name` submits the amount in minor units, from a hidden input (e.g. `123450` for $1,234.50). It used to submit the visible text.

#### Words

- `ICON_COLORS` entries no longer have English labels: `IconColor.label` is optional, and the names come from the messages.
- `ImageCropError` takes a `reason` code first, `new ImageCropError(reason, message)`, so you can show the error in your own words.
- `describeRepeat` takes the words as an optional last argument.

### New components

- **Accordion**: disclosures where one or several (`multiple`) open at a time, with ↑↓, Home and End between headings.
- **Separator**: across or upright, and `decorative` when it's only visual.
- **ToggleGroup**: buttons that stay pressed, one or several (`multiple`).
- **Toolbar**: one Tab stop, with arrow keys through its controls, a ToggleGroup's items included. Runs across or upright.
- **ButtonGroup**: buttons joined into one control, a split button's menu included.
- **HoverCard**: a glass preview of what a link points to, on hover or keyboard focus.
- **NumberField**: a number with − and + buttons and arrow keys (PageUp/PageDown for larger steps). Typed and shown in the locale's format, including percent.
- **TimeField**: hours, minutes and AM/PM as segments, in the locale's order and clock.
- **Carousel**: native scroll snapping, with glass previous/next buttons and dots in CarouselControls, and the arrow keys.
- **Resizable** (ResizablePanelGroup, ResizablePanel, ResizableHandle): drag a handle or use the arrow keys, within each panel's limits. Groups nest, and `onLayout` reports the sizes.
- **Menubar**: a row of menus with one Tab stop. ←→ move between them; with one open, ←→ open the next and hover switches.
- **NavigationMenu**: site navigation with panels of links that open on hover or click.
- **SortableTree**: drag-and-drop for groups and nested items. Drop into another group, into an open sub-item, or under another item; `accepts` says what goes where. Keyboard: ↑↓ through every allowed place, ←→ a level out or in, each step announced. Works on table rows (see Table → Reorder).
- **LocaleProvider**: the locale and every word Zen shows or announces. Pass a partial `messages` to translate or reword any of them (`ENGLISH` lists them all).

### Added to existing components

- **Menu**:
    - Submenus (MenuSub, MenuSubTrigger, MenuSubContent).
    - MenuCheckboxItem, and MenuRadioGroup with MenuRadioItem.
    - ↓ or ↑ on a MenuTrigger opens the menu at its first or last item.
- **SortableList**: `asChild` on the list and its items, to sort your own elements, such as a TableBody's rows.
- **Fields** (Input, InputGroup, MoneyInput, Select, Combobox, DatePicker, DateRangePicker, MonthPicker, ColorPicker): `size="sm" | "lg"`, at Button's heights.
- **Form submission and reset**: custom controls with a `name` are submitted with their form and reset with it. These are Combobox, the date and month pickers, MoneyInput, ColorPicker, TagInput, RepeatPicker, RangeSlider and IconPicker.
- **Props and refs**: `id`, `data-*`, `aria-*`, `style`, handlers and `ref` reach every component's element. Where a component keeps its own ref, yours is merged with it.
- **Exported props types**: every component's props type is exported (`ButtonProps`, `TabsProps`…).
- **Server components**: `'use client'` marks only modules that use React. Money, dates, `cx`, colours and the package entry can be called from server components.
- **Right to left**: layout, arrow keys, chevrons and slider fills follow `dir`. Calendar, CalendarHeatmap and Pagination use the locale's digits.
- **Focus**: every control uses the same keyboard focus ring (the `focus-ring` utility).

### Fixes

- Calendar marks today only once hydrated, so server and client render the same.
- Combobox's list is named after its field.
- Tabs without panels no longer point `aria-controls` at nothing.
- Closed popovers and dialogs stay hidden whatever `className` lays them out with.
- HoverCard and Tooltip are placed against their trigger in browsers without CSS anchor positioning.

### Tests

- Behaviour tests now run in Chromium, Firefox and WebKit, with new keyboard tests and accessibility checks of open popups in both themes. CI runs them.
