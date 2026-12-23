// Scenes drawn identically by the web and by rust/parity, to measure Zen for GPUI against the web.
import {
    Accordion,
    AccordionContent,
    AccordionItem,
    AccordionTrigger,
    Alert,
    AnimatedMoney,
    AnimatedNumber,
    Avatar,
    Backdrop,
    Badge,
    Breadcrumb,
    Breadcrumbs,
    Button,
    ButtonGroup,
    Card,
    CardDescription,
    CardHeader,
    CardTitle,
    Checkbox,
    Chip,
    CodeInput,
    Combobox,
    CommandPalette,
    ConfirmDialog,
    ComboboxList,
    ComboboxPopup,
    ComboboxSearch,
    ComboboxTrigger,
    Disclosure,
    DisclosureContent,
    DisclosureTrigger,
    EmptyState,
    Field,
    Header,
    ImageViewer,
    Input,
    InputGroup,
    InputGroupAddon,
    InputGroupInput,
    Inset,
    Kbd,
    Keypad,
    LoadMore,
    Marquee,
    Menu,
    Menubar,
    MenuCheckboxItem,
    MenuContent,
    MenuItem,
    MenuRadioGroup,
    MenuRadioItem,
    MenuSeparator,
    MenuSub,
    MenuSubContent,
    MenuSubTrigger,
    MenuTrigger,
    Meter,
    NavigationMenu,
    NavigationMenuContent,
    NavigationMenuItem,
    NavigationMenuLink,
    NavigationMenuTrigger,
    NumberField,
    PageHeader,
    Pagination,
    Pill,
    PillIndicator,
    Pills,
    Popover,
    PopoverContent,
    PopoverTrigger,
    ProgressRing,
    Radio,
    RadioCard,
    RadioCards,
    RadioGroup,
    RangeSlider,
    SeekBar,
    Segmented,
    SegmentedItem,
    Select,
    SelectGroup,
    SelectItem,
    SelectSeparator,
    Separator,
    Slider,
    Sparkline,
    Stat,
    StatRow,
    StatusPill,
    StatusPillAction,
    Step,
    Stepper,
    Tab,
    TagInput,
    TimeField,
    TabBar,
    TabBarItem,
    TabList,
    TabPanel,
    Tabs,
    Textarea,
    ToastProvider,
    useToast,
    ThemeToggle,
    Timeline,
    TimelineItem,
    Toggle,
    ToggleGroup,
    ToggleGroupItem,
    Trend,
    Calendar,
    DatePicker,
    Dialog,
    DialogClose,
    DialogFooter,
    MonthPicker,
    MoneyInput,
    ColorPicker,
    ColorPanel,
    IconPicker,
    RepeatPicker,
    CodeBlock,
    EditableCell,
    FileDrop,
    FilterBar,
    FilterChip,
    SideNav,
    SideNavGroup,
    SideNavLink,
    TableOfContents,
    Toolbar,
    ToolbarSeparator,
    PlayerBar,
    Table,
    TableBody,
    TableCell,
    TableContainer,
    TableFooter,
    TableFooterCell,
    TableHead,
    TableHeader,
    TableRow,
    TableSelectCell,
    TableSelectHead,
    TreeRow,
    TreeCell,
    TreeLabel,
    useTree,
    ResizableHandle,
    ResizablePanel,
    ResizablePanelGroup,
    SortableHandle,
    SortableItem,
    SortableList,
    TableSwipeAction,
    TableSwipeRow,
    Carousel,
    CarouselContent,
    CarouselControls,
    CarouselDots,
    CarouselItem,
    CarouselNext,
    CarouselPrevious,
    CalendarHeatmap,
    Chart,
    ChartArea,
    ChartBar,
    ChartLine,
    ChartReference,
    AllocationBar,
    DonutChart,
    Canvas,
    CanvasItem,
} from '@rinzai/zen';
import ArrowLeft from '@zen/icons/arrow-left';
import ChartIcon from '@zen/icons/chart-bar';
import CalendarIcon from '@zen/icons/calendar';
import ChevronLeft from '@zen/icons/chevron-left';
import Play from '@zen/icons/play';
import Search from '@zen/icons/search';
import Settings from '@zen/icons/settings';
import XMark from '@zen/icons/x-mark';
import { type CSSProperties, type ReactNode, useEffect, useRef, useState } from 'react';

import topo from '../../../web/packages/backdrop/examples/topo.svg';

export const SIZE = { width: 480, height: 360 };

const ok = (token: string, alpha = 1) => `oklch(var(--${token}) / ${alpha})`;

export const COLOR_TOKENS = [
    'background',
    'foreground',
    'card',
    'popover',
    'primary',
    'primary-foreground',
    'secondary',
    'muted',
    'muted-foreground',
    'accent',
    'destructive',
    'destructive-foreground',
    'border',
    'input',
    'ring',
    'glow',
    'glow-2',
    'tint',
];

const row: CSSProperties = {
    display: 'flex',
    gap: 16,
    alignItems: 'flex-start',
};

function Colors() {
    return (
        <div
            style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(6, 48px)',
                gap: 8,
            }}
        >
            {COLOR_TOKENS.map((t) => (
                <div key={t} style={{ width: 48, height: 48, background: ok(t) }} />
            ))}
        </div>
    );
}

const RADII = [
    'calc(var(--radius) - 4px)',
    'calc(var(--radius) - 2px)',
    'var(--radius)',
    'calc(var(--radius) + 2px)',
    '9999px',
];

function Borders() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={row}>
                {RADII.map((r) => (
                    <div
                        key={r}
                        style={{
                            width: 72,
                            height: 56,
                            borderRadius: r,
                            border: `1px solid ${ok('tint', 0.1)}`,
                            background: ok('tint', 0.03),
                        }}
                    />
                ))}
            </div>
            <div style={row}>
                {RADII.map((r) => (
                    <div
                        key={r}
                        style={{
                            width: 72,
                            height: 56,
                            borderRadius: r,
                            border: `2px solid ${ok('ring', 0.5)}`,
                            background: ok('primary', 0.15),
                        }}
                    />
                ))}
            </div>
        </div>
    );
}

function Shadows() {
    const box: CSSProperties = {
        width: 120,
        height: 88,
        borderRadius: 'var(--radius)',
        background: ok('card'),
    };
    return (
        <div style={{ ...row, gap: 32, paddingTop: 24 }}>
            <div style={{ ...box, boxShadow: 'var(--glass-shadow)' }} />
            <div style={{ ...box, boxShadow: 'var(--popup-shadow)' }} />
            <div
                style={{
                    ...box,
                    boxShadow:
                        'inset 0 1px 0 hsl(0 0% 100% / 0.06), 0 0 0 1px oklch(var(--glow) / 0.55), 0 0 22px -6px oklch(var(--glow) / 0.7)',
                }}
            />
        </div>
    );
}

function Gradients() {
    const box: CSSProperties = {
        width: 200,
        height: 120,
        borderRadius: 'var(--radius)',
    };
    return (
        <div style={row}>
            <div
                style={{
                    ...box,
                    background: `linear-gradient(180deg, ${ok('card', 0.82)}, ${ok('card', 0.7)})`,
                }}
            />
            <div
                style={{
                    ...box,
                    background: `linear-gradient(to bottom, oklch(1 0 0 / 0.16), transparent), ${ok('primary')}`,
                }}
            />
        </div>
    );
}

// Radial and multi-stop gradients, as Zen's glows, lights, aurora, vignette and tracks use them.
function Radial() {
    const cell = (i: number): CSSProperties => ({
        position: 'absolute',
        left: (i % 3) * 148,
        top: Math.floor(i / 3) * 116,
        width: 140,
        height: 100,
        borderRadius: 'var(--radius)',
    });
    const backgrounds = [
        `radial-gradient(120px circle at 30px 20px, ${ok('glow', 0.7)}, ${ok('glow-2', 0.2)} 40%, transparent 65%)`,
        `radial-gradient(60px circle at center, ${ok('glow', 0.9)}, ${ok('glow-2', 0.3)} 45%, transparent 70%)`,
        `radial-gradient(ellipse at 50% 20%, transparent 40%, ${ok('background', 0.85)} 100%), ${ok('primary')}`,
        `radial-gradient(circle at 30% 25%, ${ok('glow', 0.9)}, ${ok('primary', 0.55)})`,
        `radial-gradient(circle 80px at calc(100% - 20px) calc(100% + 10px), ${ok('glow-2', 0.7)}, transparent)`,
        `radial-gradient(circle closest-side at 30% 50%, ${ok('glow')}, transparent)`,
        `radial-gradient(ellipse 60px 30px at 50% 50%, ${ok('destructive')}, transparent)`,
        `linear-gradient(to right, ${ok('muted')} 30%, ${ok('primary')} 30% 70%, ${ok('muted')} 70%)`,
        `linear-gradient(135deg, ${ok('primary')}, ${ok('glow-2', 0.3)})`,
    ];
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            {backgrounds.map((background, i) => (
                <div key={i} style={{ ...cell(i), background }} />
            ))}
        </div>
    );
}

const SIZES = [12, 14, 16, 20, 24];
const WEIGHTS = [400, 500, 600, 700];

function Text() {
    return (
        <div
            style={{
                display: 'flex',
                flexDirection: 'column',
                gap: 6,
                color: ok('foreground'),
            }}
        >
            {SIZES.map((s) => (
                <div key={s} style={{ fontSize: s, lineHeight: 1.4 }}>
                    Glass tokens {s}
                </div>
            ))}
            {WEIGHTS.map((w) => (
                <div key={w} style={{ fontSize: 16, fontWeight: w, lineHeight: 1.4 }}>
                    Weight {w} Hamburgefonts
                </div>
            ))}
            <div
                style={{
                    fontSize: 32,
                    fontWeight: 600,
                    letterSpacing: '-0.025em',
                    lineHeight: 1.2,
                }}
            >
                Tight heading
            </div>
            <div style={{ fontSize: 14, color: ok('muted-foreground'), lineHeight: 1.4 }}>
                Muted text in the muted colour
            </div>
        </div>
    );
}

// Busy colour behind glass, so blur and saturation show.
function Behind() {
    const blob = (left: number, top: number, size: number, color: string): CSSProperties => ({
        position: 'absolute',
        left,
        top,
        width: size,
        height: size,
        borderRadius: 9999,
        background: color,
    });
    return (
        <>
            <div style={blob(20, 30, 120, ok('primary'))} />
            <div style={blob(170, 120, 90, ok('glow-2'))} />
            <div style={blob(300, 20, 110, ok('destructive'))} />
            <div
                style={{
                    position: 'absolute',
                    left: 40,
                    top: 190,
                    width: 400,
                    height: 24,
                    background: ok('foreground', 0.8),
                }}
            />
            <div
                style={{
                    position: 'absolute',
                    left: 60,
                    top: 250,
                    fontSize: 28,
                    fontWeight: 600,
                    color: ok('foreground'),
                }}
            >
                Behind the glass
            </div>
        </>
    );
}

function Glass() {
    const card = (left: number, blur: boolean): CSSProperties => ({
        position: 'absolute',
        left,
        top: 60,
        width: 200,
        height: 240,
        borderRadius: 'calc(var(--radius) + 2px)',
        background: `linear-gradient(180deg, ${ok('card', 0.82)}, ${ok('card', 0.7)})`,
        border: `1px solid ${ok('tint', 0.07)}`,
        boxShadow: 'inset 0 1px 0 hsl(0 0% 100% / 0.06), var(--glass-shadow)',
        ...(blur ? { backdropFilter: 'blur(18px) saturate(1.4)' } : {}),
    });
    return (
        <div style={{ position: 'absolute', inset: 0 }}>
            <Behind />
            <div style={card(16, false)} />
            <div style={card(248, true)} />
        </div>
    );
}

// Zen's effects: the pointer light on an edge, the dot grid and its lit dots, a mask fade,
// glowing and aurora text, and a group faded and moved as one, as motion does.
function Effects() {
    const cell = (i: number): CSSProperties => ({
        position: 'absolute',
        left: (i % 3) * 148,
        top: Math.floor(i / 3) * 116,
        width: 140,
        height: 100,
        borderRadius: 'var(--radius)',
    });
    const strength = 'var(--glow-strength)';
    const light = (x: number, y: number) =>
        `radial-gradient(360px circle at ${x}px ${y}px, oklch(var(--glow) / calc(0.7 * ${strength})), oklch(var(--glow-2) / calc(0.2 * ${strength})) 40%, transparent 65%)`;
    const edge = (i: number, x: number, y: number) => (
        <div key={i} style={{ ...cell(i), background: ok('card'), border: `1px solid ${ok('tint', 0.07)}` }}>
            <div
                style={{
                    position: 'absolute',
                    inset: 0,
                    borderRadius: 'inherit',
                    border: '1px solid transparent',
                    background: light(x, y),
                    backgroundOrigin: 'border-box',
                    mask: 'linear-gradient(#000 0 0) padding-box exclude, linear-gradient(#000 0 0)',
                }}
            />
        </div>
    );
    const dots = (size: number) => `radial-gradient(circle, #000 1px, transparent 1px) 0 0 / ${size}px ${size}px`;
    const text: CSSProperties = {
        position: 'absolute',
        width: 140,
        height: 40,
        fontSize: 28,
        fontWeight: 600,
        lineHeight: '40px',
    };
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            {edge(0, 30, 20)}
            {edge(1, 70, 50)}
            {edge(2, 140, 100)}
            <div
                style={{
                    ...cell(3),
                    backgroundImage: `radial-gradient(circle, ${ok('foreground', 0.5)} 1px, transparent 1px)`,
                    backgroundSize: '12px 12px',
                }}
            />
            <div
                style={{
                    ...cell(4),
                    background: `radial-gradient(120px circle at 70px 50px, ${ok('glow', 0.9)}, ${ok('glow-2', 0.3)} 45%, transparent 70%)`,
                    mask: dots(12),
                }}
            />
            <div
                style={{
                    ...cell(5),
                    background: ok('primary'),
                    maskImage: 'linear-gradient(to right, transparent, #000 2rem, #000 calc(100% - 1rem), transparent)',
                }}
            />
            <div
                style={{
                    ...text,
                    left: 0,
                    top: 262,
                    color: ok('foreground'),
                    textShadow: `0 0 18px oklch(var(--glow) / calc(0.55 * ${strength}))`,
                }}
            >
                Glow
            </div>
            <div
                style={{
                    ...text,
                    left: 148,
                    top: 262,
                    background: `linear-gradient(100deg, oklch(0.98 0 0), ${ok('primary')} 85%)`,
                    backgroundClip: 'text',
                    color: 'transparent',
                }}
            >
                Aurora
            </div>
            <div style={{ ...cell(8), opacity: 0.5, transform: 'translate(10px, 4px) scale(0.9)' }}>
                {[
                    [20, 20, 'primary'],
                    [55, 30, 'glow-2'],
                ].map(([left, top, token]) => (
                    <div
                        key={token}
                        style={{
                            position: 'absolute',
                            left,
                            top,
                            width: 60,
                            height: 60,
                            borderRadius: 9999,
                            background: ok(token as string),
                        }}
                    />
                ))}
            </div>
        </div>
    );
}

// Zen's animations stopped partway: each cell is one at `at` ms in, as Motion.at gives it.
const MOTIONS: { at: number; animation: string; delay: number }[] = [
    { at: 60, animation: 'zen-rise 0.5s var(--ease-out-soft)', delay: 0 },
    { at: 150, animation: 'zen-rise 0.5s var(--ease-out-soft)', delay: 0 },
    { at: 200, animation: 'zen-rise 0.5s var(--ease-out-soft)', delay: 100 },
    { at: 100, animation: 'zen-reveal 0.45s var(--ease-out-soft)', delay: 0 },
    { at: 80, animation: 'zen-bar-in 0.3s var(--ease-out-soft)', delay: 0 },
    { at: 60, animation: 'parity-dialog 0.2s var(--ease-out-soft)', delay: 0 },
    { at: 120, animation: 'parity-pop var(--duration-spring-pop) var(--ease-spring-pop)', delay: 0 },
    { at: 260, animation: 'parity-pop var(--duration-spring-pop) var(--ease-spring-pop)', delay: 0 },
    { at: 900, animation: 'zen-ring-burst 0.9s var(--ease-out-soft)', delay: 500 },
];

function Motion() {
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            <style>{`
                @keyframes parity-dialog { from { opacity: 0; scale: 0.95; } }
                @keyframes parity-pop { from { scale: 0; } }
            `}</style>
            {MOTIONS.map(({ at, animation, delay }, i) => (
                <div
                    key={i}
                    style={{
                        position: 'absolute',
                        left: (i % 3) * 148 + 20,
                        top: Math.floor(i / 3) * 116 + 20,
                        width: 100,
                        height: 60,
                        borderRadius: 'var(--radius)',
                        background: ok('primary', 0.6),
                        border: `1px solid ${ok('tint', 0.3)}`,
                        animation: `${animation} both`,
                        animationDelay: `${delay - at}ms`,
                        animationPlayState: 'paused',
                    }}
                />
            ))}
        </div>
    );
}

const line: CSSProperties = { display: 'flex', gap: 12, alignItems: 'center' };

function Buttons() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 20 }}>
            <div style={line}>
                <Button>Save</Button>
                <Button variant="secondary">Secondary</Button>
                <Button variant="outline">Outline</Button>
                <Button variant="ghost">Ghost</Button>
            </div>
            <div style={line}>
                <Button size="sm">Small</Button>
                <Button size="lg">Large</Button>
                <Button variant="link">Link</Button>
                <Button variant="link" tone="muted">
                    Muted
                </Button>
            </div>
            <div style={line}>
                <Button tone="negative">Delete</Button>
                <Button variant="ghost" tone="negative">
                    Remove
                </Button>
                <Button disabled>Disabled</Button>
            </div>
            <div style={line}>
                <Button size="icon" aria-label="Search">
                    <Search />
                </Button>
                <Button size="icon-sm" variant="outline" aria-label="Back">
                    <ChevronLeft />
                </Button>
                <Button size="icon-lg" variant="secondary" aria-label="Settings">
                    <Settings />
                </Button>
                <Button size="icon-xs" variant="ghost" aria-label="Close">
                    <XMark />
                </Button>
                <Button variant="outline">
                    <ArrowLeft />
                    Back
                </Button>
            </div>
        </div>
    );
}

function Labels() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={line}>
                <Badge>New</Badge>
                <Badge variant="secondary">Draft</Badge>
                <Badge variant="outline">Beta</Badge>
                <Badge tone="positive">Paid</Badge>
                <Badge tone="negative">Overdue</Badge>
            </div>
            <div style={{ ...line, gap: 4 }}>
                <Kbd>Ctrl</Kbd>
                <Kbd>Shift</Kbd>
                <Kbd>K</Kbd>
            </div>
            <Separator />
            <div style={{ ...line, gap: 8 }}>
                <Chip pressed>All</Chip>
                <Chip>Income</Chip>
                <Chip>Spending</Chip>
                <Chip disabled>Archived</Chip>
            </div>
            <div style={{ ...line, gap: 8 }}>
                <StatusPill>Syncing</StatusPill>
                <StatusPill tone="positive">Saved</StatusPill>
                <StatusPill tone="negative">
                    Failed
                    <StatusPillAction>Retry</StatusPillAction>
                </StatusPill>
                <StatusPill tone="positive" quiet>
                    Saved 2h ago
                </StatusPill>
            </div>
            <div style={{ ...line, height: 24, fontSize: 14 }}>
                <span>Left</span>
                <Separator orientation="vertical" />
                <span>Right</span>
            </div>
        </div>
    );
}

function Cards() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <Card>
                <CardHeader>
                    <CardTitle>Monthly budget</CardTitle>
                    <CardDescription>December</CardDescription>
                </CardHeader>
                <p style={{ fontSize: 14, lineHeight: '20px' }}>Spending is on track.</p>
            </Card>
            <StatRow>
                <Stat label="Income" value="4,200" hint="+12% on November" />
                <Stat label="Saved" value="1,150" tone="positive" />
                <Stat label="Over" value="-320" tone="negative" />
            </StatRow>
        </div>
    );
}

function Notices() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
            <Alert>Changes sync when you're back online.</Alert>
            <Alert tone="positive" title="Payment sent">
                Arrives in one or two days.
            </Alert>
            <Alert tone="negative">Card declined.</Alert>
            <Alert tone="negative" plain>
                Amount is required.
            </Alert>
            <div style={{ display: 'flex', gap: 12 }}>
                <Inset style={{ fontSize: 14 }}>Tile</Inset>
                <Inset tone="positive" style={{ fontSize: 14 }}>
                    Positive
                </Inset>
                <Inset bordered tone="negative" style={{ fontSize: 14 }}>
                    Panel
                </Inset>
            </div>
        </div>
    );
}

function Empty() {
    return (
        <EmptyState
            icon={<ChartIcon />}
            title="No reports yet"
            description="Reports appear here once a month has closed."
        >
            <Button>Create one</Button>
        </EmptyState>
    );
}

function Heading() {
    return (
        <PageHeader
            eyebrow="Overview"
            title="Good evening"
            lead="Everything you planned this month, and how it went."
        />
    );
}

function People() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={line}>
                <Avatar name="Ada" />
                <Avatar name="zoë" className="size-12 text-lg" />
                <Breadcrumbs>
                    <Breadcrumb href="#">Home</Breadcrumb>
                    <Breadcrumb href="#">Reports</Breadcrumb>
                    <Breadcrumb current>December</Breadcrumb>
                </Breadcrumbs>
            </div>
            <div style={line}>
                <Trend value={0.124}>vs last month</Trend>
                <Trend value={0.05} good="down" />
                <Trend value={0} />
            </div>
            <Timeline>
                <TimelineItem title="Budget set" time="Dec 1" />
                <TimelineItem title="Rent paid" time="Dec 3" icon={<CalendarIcon className="size-3.5" />}>
                    On time, as every month.
                </TimelineItem>
                <TimelineItem title="Saving now" time="Today" active />
            </Timeline>
        </div>
    );
}

function Choices() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={{ ...line, gap: 16 }}>
                <Toggle aria-label="Off" />
                <Toggle aria-label="On" defaultChecked />
                <Toggle aria-label="Disabled" disabled />
                <Checkbox aria-label="Unchecked" />
                <Checkbox aria-label="Checked" defaultChecked />
                <Checkbox aria-label="Some" indeterminate />
                <Checkbox aria-label="Invalid" aria-invalid />
                <Checkbox aria-label="Disabled" disabled defaultChecked />
            </div>
            <Checkbox defaultChecked description="Weekly, on Mondays.">
                Email me a summary
            </Checkbox>
            <div style={{ ...line, alignItems: 'flex-start', gap: 32 }}>
                <RadioGroup label="Plan" defaultValue="pro">
                    <Radio value="free">Free</Radio>
                    <Radio value="pro" description="Everything, monthly.">
                        Pro
                    </Radio>
                    <Radio value="team" disabled>
                        Team
                    </Radio>
                </RadioGroup>
                <RadioGroup label="Size" orientation="horizontal" aria-label="Size">
                    <Radio value="s">S</Radio>
                    <Radio value="m">M</Radio>
                    <Radio value="l">L</Radio>
                </RadioGroup>
            </div>
        </div>
    );
}

function Groups() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16, alignItems: 'flex-start' }}>
            <ButtonGroup aria-label="Month">
                <Button variant="outline">Previous</Button>
                <Button variant="outline">Today</Button>
                <Button variant="outline">Next</Button>
            </ButtonGroup>
            <ToggleGroup aria-label="Style" multiple defaultValue={['bold', 'underline']}>
                <ToggleGroupItem value="bold">Bold</ToggleGroupItem>
                <ToggleGroupItem value="italic">Italic</ToggleGroupItem>
                <ToggleGroupItem value="underline">Underline</ToggleGroupItem>
                <ToggleGroupItem value="strike" disabled>
                    Strike
                </ToggleGroupItem>
            </ToggleGroup>
            <Segmented label="View" defaultValue="week">
                <SegmentedItem value="day">Day</SegmentedItem>
                <SegmentedItem value="week">Week</SegmentedItem>
                <SegmentedItem value="month">Month</SegmentedItem>
                <SegmentedItem value="year" disabled>
                    Year
                </SegmentedItem>
            </Segmented>
            <ButtonGroup orientation="vertical" aria-label="Sort">
                <Button variant="outline" size="sm">
                    Newest
                </Button>
                <Button variant="outline" size="sm">
                    Oldest
                </Button>
            </ButtonGroup>
        </div>
    );
}

function TabScene() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16, alignItems: 'flex-start' }}>
            <Tabs defaultValue="summary" className="w-full">
                <TabList>
                    <Tab value="summary">Summary</Tab>
                    <Tab value="budgets">Budgets</Tab>
                    <Tab value="notes" disabled>
                        Notes
                    </Tab>
                </TabList>
                <TabPanel value="summary" className="text-sm">
                    Spent this month, $210 less than last.
                </TabPanel>
                <TabPanel value="budgets">Budgets</TabPanel>
            </Tabs>
            <Tabs defaultValue="year">
                <TabList variant="pills">
                    <Tab value="month">Month</Tab>
                    <Tab value="year">Year</Tab>
                </TabList>
            </Tabs>
            <Pills>
                <PillIndicator />
                <Pill href="#">Month</Pill>
                <Pill href="#" active>
                    Planner
                </Pill>
                <Pill href="#">Goals</Pill>
            </Pills>
        </div>
    );
}

function BarScene() {
    return (
        <div>
            <TabBar hideFrom={false}>
                <TabBarItem href="#" icon={<ChartIcon />} active>
                    Month
                </TabBarItem>
                <TabBarItem href="#" icon={<CalendarIcon />}>
                    Planner
                </TabBarItem>
                <TabBarItem href="#" icon={<Settings />}>
                    Settings
                </TabBarItem>
            </TabBar>
        </div>
    );
}

function Steps() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <RadioCards label="Plan" defaultValue="pro" className="grid grid-cols-3 gap-2">
                <RadioCard value="free">Free</RadioCard>
                <RadioCard value="pro">Pro</RadioCard>
                <RadioCard value="team" disabled>
                    Team
                </RadioCard>
            </RadioCards>
            <Pagination page={5} count={12} onPageChange={() => {}} />
            <Pagination page={1} count={4} onPageChange={() => {}} />
            <Stepper value={1}>
                <Step>Account</Step>
                <Step>Plan</Step>
                <Step>Payment</Step>
            </Stepper>
        </div>
    );
}

function Folds() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
            <div style={{ ...line, alignItems: 'flex-start', gap: 32 }}>
                <div>
                    <Disclosure defaultOpen>
                        <DisclosureTrigger>Advanced</DisclosureTrigger>
                        <DisclosureContent className="text-sm">Hidden until asked for.</DisclosureContent>
                    </Disclosure>
                </div>
                <div>
                    <Disclosure>
                        <DisclosureTrigger>Closed</DisclosureTrigger>
                        <DisclosureContent>Nothing yet.</DisclosureContent>
                    </Disclosure>
                </div>
                <ThemeToggle />
            </div>
            <Accordion defaultValue="fees">
                <AccordionItem value="fees">
                    <AccordionTrigger>Are there fees?</AccordionTrigger>
                    <AccordionContent>None, on any plan.</AccordionContent>
                </AccordionItem>
                <AccordionItem value="cancel">
                    <AccordionTrigger>Can I cancel?</AccordionTrigger>
                    <AccordionContent>Any time.</AccordionContent>
                </AccordionItem>
            </Accordion>
            <LoadMore hasMore auto={false} onLoadMore={() => {}} />
            <LoadMore hasMore auto={false} failed onLoadMore={() => {}} />
        </div>
    );
}

function Sliders() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <Slider aria-label="Volume" defaultValue={40} />
            <Slider aria-label="Small" defaultValue={70} size="sm" />
            <Slider aria-label="Off" defaultValue={25} disabled />
            <Slider
                aria-label="Hue"
                defaultValue={50}
                trackBackground="linear-gradient(to right, oklch(var(--primary)), oklch(var(--destructive)))"
                thumbColor="oklch(var(--destructive))"
            />
            <RangeSlider label="Price" defaultValue={[20, 60]} />
            <RangeSlider label="Small price" defaultValue={[10, 90]} size="sm" />
            <SeekBar currentTime={65} duration={187} buffered={120} onSeek={() => {}} />
            <SeekBar currentTime={30} duration={187} times="below" onSeek={() => {}} />
        </div>
    );
}

function Measures() {
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <Meter value={40} label="Food" detail="400 / 1,000" hint="600 left" />
            <Meter value={90} label="Fun" detail="90 / 100" marks={[25, 50, 75]} />
            <Meter value={120} label="Travel" detail="120 / 100" hint="20 over" />
            <div style={{ ...line, gap: 16 }}>
                <ProgressRing value={0.62} label="Goal">
                    <span style={{ fontSize: 14, fontWeight: 600 }}>62%</span>
                </ProgressRing>
                <Sparkline values={[3, 5, 4, 8, 6, NaN, 7, 9, 12]} />
                <Sparkline values={[9, 7, 8, 4, 3]} tone="negative" area={false} />
                <AnimatedNumber value={1234} fromZero={false} className="text-xl font-semibold" />
            </div>
            <div style={{ width: 160, fontSize: 14 }}>
                <Marquee>A song with a title far too long to fit</Marquee>
            </div>
        </div>
    );
}

function Fields() {
    return (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16, alignItems: 'start' }}>
            <Input defaultValue="Groceries" />
            <Input placeholder="Search" />
            <Input size="sm" defaultValue="Small" />
            <Input size="lg" defaultValue="Large" disabled />
            <Field label="Amount" hint="Each month">
                <InputGroup>
                    <InputGroupAddon>USD</InputGroupAddon>
                    <InputGroupInput defaultValue="1,250" />
                </InputGroup>
            </Field>
            <Field label="Email" error="That isn't an address">
                <Input defaultValue="ana@" />
            </Field>
            <Textarea defaultValue={'Rent goes out on the first, food every week.'} style={{ height: 96 }} />
            <Input type="password" defaultValue="secret" />
        </div>
    );
}

function Entries() {
    const [typed, setTyped] = useState('');
    return (
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16, alignItems: 'start' }}>
            <div style={{ display: 'grid', gridTemplateColumns: '100%', gap: 16, justifyItems: 'start' }}>
                <NumberField aria-label="Seats" defaultValue={12} min={0} />
                <NumberField
                    aria-label="Rate"
                    defaultValue={0.125}
                    max={0.125}
                    formatOptions={{ style: 'percent', maximumFractionDigits: 1 }}
                />
                <CodeInput aria-label="Code" length={4} defaultValue="407" />
                <TagInput
                    aria-label="Tags"
                    defaultValue={['food', 'rent', 'savings', 'holidays', 'gifts']}
                    placeholder="Add a tag"
                />
                <span style={{ fontSize: 24, lineHeight: '32px', fontWeight: 600 }}>
                    <AnimatedMoney value={1250000} currency="USD" fromZero={false} />
                </span>
            </div>
            <div style={{ display: 'grid', gap: 16, justifyItems: 'start' }}>
                <TimeField aria-label="Starts" defaultValue="15:05" locale="en-US" />
                <TimeField aria-label="Ends" size="sm" locale="en-GB" />
                <Keypad value={typed} onValueChange={setTyped} style={{ width: '100%' }} />
            </div>
        </div>
    );
}

function Popups() {
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            <div style={{ position: 'absolute', left: 0, top: 0 }}>
                <Popover defaultOpen>
                    <PopoverTrigger asChild>
                        <Button variant="outline">Filters</Button>
                    </PopoverTrigger>
                    <PopoverContent align="start" style={{ width: 220, padding: 16 }}>
                        <div style={{ fontSize: 14, lineHeight: '20px', fontWeight: 500 }}>Show</div>
                        <div style={{ marginTop: 8, display: 'flex' }}>
                            <Checkbox defaultChecked>Paid</Checkbox>
                        </div>
                        <div style={{ marginTop: 8, display: 'flex' }}>
                            <Checkbox>Due</Checkbox>
                        </div>
                    </PopoverContent>
                </Popover>
            </div>
            {/* Glass blurs what's behind it. */}
            <div style={{ position: 'absolute', left: 120, top: 56, width: 40, height: 40, background: '#22c55e' }} />
            <div style={{ position: 'absolute', left: 260, top: 8, fontSize: 14, lineHeight: '20px' }}>
                Beside the popover
            </div>
        </div>
    );
}

function Menus() {
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            <div style={{ position: 'absolute', left: 0, top: 0 }}>
                <Menubar aria-label="App">
                    {['File', 'Edit', 'View'].map((label) => (
                        <Menu key={label}>
                            <MenuTrigger>{label}</MenuTrigger>
                            <MenuContent>
                                <MenuItem>New</MenuItem>
                            </MenuContent>
                        </Menu>
                    ))}
                </Menubar>
            </div>
            <div style={{ position: 'absolute', left: 200, top: 0 }}>
                <Menu defaultOpen>
                    <MenuTrigger asChild>
                        <Button variant="outline">View</Button>
                    </MenuTrigger>
                    <MenuContent align="start" style={{ width: 224 }}>
                        <MenuItem icon={<Settings className="size-4" />}>Settings</MenuItem>
                        <MenuItem disabled>Archive</MenuItem>
                        <MenuCheckboxItem defaultChecked>Category</MenuCheckboxItem>
                        <MenuCheckboxItem>Notes</MenuCheckboxItem>
                        <MenuSeparator />
                        <MenuRadioGroup defaultValue="date">
                            <MenuRadioItem value="date">Newest first</MenuRadioItem>
                        </MenuRadioGroup>
                        <MenuSub>
                            <MenuSubTrigger>Export</MenuSubTrigger>
                            <MenuSubContent>
                                <MenuItem>CSV</MenuItem>
                            </MenuSubContent>
                        </MenuSub>
                        <MenuItem tone="negative">Delete</MenuItem>
                    </MenuContent>
                </Menu>
            </div>
        </div>
    );
}

// Opens a control the page has no prop to open.
function Opened({ children, on = '[role=combobox]' }: { children: ReactNode; on?: string }) {
    const ref = useRef<HTMLDivElement>(null);
    const done = useRef(false);
    useEffect(() => {
        // Once, though strict mode runs effects twice.
        if (!done.current) ref.current?.querySelector<HTMLElement>(on)?.click();
        done.current = true;
    }, [on]);
    return <div ref={ref}>{children}</div>;
}

const TAGS = ['Food', 'Rent', 'Travel', 'Gifts', 'Fun'];

function Selects() {
    const at = (left: number, top: number, width?: number) => ({ position: 'absolute', left, top, width }) as const;
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            <div style={at(0, 0, 200)}>
                <Select defaultValue="rent">
                    <SelectItem value="rent">Rent</SelectItem>
                </Select>
            </div>
            <div style={at(232, 0, 200)}>
                <Select size="sm">
                    <SelectItem value="rent">Rent</SelectItem>
                </Select>
            </div>
            <div style={at(0, 56)}>
                <Combobox items={TAGS} multiple defaultValue={['Food', 'Rent', 'Travel', 'Gifts']}>
                    <ComboboxTrigger />
                </Combobox>
            </div>
            <div style={at(0, 112, 224)}>
                <Opened>
                    <Select defaultValue="rent">
                        <SelectGroup label="Home">
                            <SelectItem value="rent">Rent</SelectItem>
                            <SelectItem value="power" disabled>
                                Power
                            </SelectItem>
                        </SelectGroup>
                        <SelectSeparator />
                        <SelectGroup label="Out">
                            <SelectItem value="food">Food</SelectItem>
                        </SelectGroup>
                    </Select>
                </Opened>
            </div>
        </div>
    );
}

function ComboboxOpen() {
    return (
        <Opened>
            <Combobox items={TAGS} defaultValue="Rent">
                <ComboboxTrigger />
                <ComboboxPopup>
                    <ComboboxSearch />
                    <ComboboxList />
                </ComboboxPopup>
            </Combobox>
        </Opened>
    );
}

function Bar() {
    return (
        // Its own scroller: the header is sticky, and the scene's padding would hold it 16px down.
        <div style={{ position: 'relative', height: 'calc(100% + 32px)', margin: -16, overflow: 'auto' }}>
            <Header skipLabel={null}>
                <span style={{ fontWeight: 600 }}>Zen</span>
                <Button variant="ghost" size="sm">
                    Sign in
                </Button>
            </Header>
            <p style={{ padding: 16, fontSize: 14, lineHeight: '20px' }}>Content under the bar.</p>
        </div>
    );
}

function CalendarScene() {
    return <Calendar mode="range" defaultValue={{ start: '2026-09-28', end: '2026-10-14' }} defaultMonth="2026-10" />;
}

function DatePickerScene() {
    return (
        <div style={{ position: 'relative', height: '100%' }}>
            <div style={{ position: 'absolute', right: 0, top: 0, width: 160 }}>
                <DatePicker />
            </div>
            <div style={{ position: 'absolute', right: 0, top: 56, width: 160 }}>
                <MonthPicker defaultValue="2026-09" />
            </div>
            <div style={{ position: 'absolute', left: 0, top: -8, width: 224 }}>
                <Opened>
                    <DatePicker size="sm" defaultValue="2026-10-14" />
                </Opened>
            </div>
        </div>
    );
}

function MonthPickerScene() {
    return (
        <div style={{ width: 224 }}>
            <Opened>
                <MonthPicker defaultValue="2026-09" max="2026-11" clearable />
            </Opened>
        </div>
    );
}

function MoneyScene() {
    const convert = {
        currencies: ['USD', 'GBP'],
        loadRates: () => ({ base: 'EUR', date: '2026-09-29', rates: { INR: 98.4, USD: 1.17, GBP: 0.87 } }) as const,
        source: 'ECB',
    };
    const initial = { currency: 'USD', amount: 1250, rate: 84.1, date: '2026-09-29' } as const;
    return (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 16, width: 320 }}>
            <MoneyInput currency="INR" locale="en-IN" defaultValue={15200000} />
            <MoneyInput currency="USD" locale="en-US" defaultValue={1640050} compact className="w-36" />
            <MoneyInput currency="INR" locale="en-IN" defaultValue={3274000} convert={convert} />
            <MoneyInput currency="INR" locale="en-IN" convert={{ ...convert, initial }} />
        </div>
    );
}

function DialogScene() {
    return (
        <div>
            <Card style={{ width: 300, padding: 20 }}>Behind it</Card>
            <Dialog open onOpenChange={() => {}} title="Edit goal" description="Its name, and how much to put by.">
                <Input defaultValue="Bike" />
                <DialogFooter>
                    <DialogClose variant="outline">Cancel</DialogClose>
                    <Button>Save</Button>
                </DialogFooter>
            </Dialog>
        </div>
    );
}

function SheetScene() {
    return (
        <div>
            <Card style={{ width: 300, padding: 20 }}>Behind it</Card>
            <Dialog open onOpenChange={() => {}} title="Filters" side="bottom">
                What to show
            </Dialog>
        </div>
    );
}

function CommandPaletteScene() {
    const go = (label: string, icon: ReactNode, group: string, hint?: string) => ({
        label,
        icon,
        group,
        hint,
        onSelect: () => {},
    });
    return (
        <CommandPalette
            open
            onOpenChange={() => {}}
            items={[
                go('Calendar', <CalendarIcon />, 'Pages', 'G then C'),
                go('Reports', <ChartIcon />, 'Pages'),
                go('Settings', <Settings />, 'Pages'),
                go('Go back', <ArrowLeft />, 'Actions', 'Alt ←'),
            ]}
        />
    );
}

function ConfirmDialogScene() {
    return (
        <ConfirmDialog
            open
            onOpenChange={() => {}}
            onConfirm={() => {}}
            title="Delete this goal?"
            description="Its entries stay. This can't be undone."
            confirmLabel="Delete"
            tone="negative"
        />
    );
}

function ToastsScene() {
    const Show = () => {
        const toast = useToast();
        const done = useRef(false);
        useEffect(() => {
            if (done.current) return;
            done.current = true;
            toast('Kept', { timeout: 0 });
            toast('Goal reached', { tone: 'positive', timeout: 0 });
            toast("Couldn't save the entry", {
                description: "The bank's server didn't answer.",
                tone: 'negative',
                timeout: 0,
                action: { label: 'Try again', onClick: () => {} },
            });
        }, [toast]);
        return null;
    };
    return (
        <ToastProvider>
            <Card style={{ width: 300, padding: 20 }}>Behind them</Card>
            <Show />
        </ToastProvider>
    );
}

function NavigationMenuScene() {
    return (
        <Opened on="[data-plan]">
            <NavigationMenu>
                <NavigationMenuItem>
                    <NavigationMenuLink active>Overview</NavigationMenuLink>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger data-plan="">Plan</NavigationMenuTrigger>
                    <NavigationMenuContent className="grid w-[22rem] grid-cols-2 gap-1">
                        <NavigationMenuLink active description="Limits for each category.">
                            Budgets
                        </NavigationMenuLink>
                        <NavigationMenuLink description="Savings with a target and a date.">Goals</NavigationMenuLink>
                        <NavigationMenuLink description="What's due, and when it repeats.">Bills</NavigationMenuLink>
                        <NavigationMenuLink>Planner</NavigationMenuLink>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuTrigger>Reports</NavigationMenuTrigger>
                    <NavigationMenuContent className="flex w-60 flex-col">
                        <NavigationMenuLink>Spending</NavigationMenuLink>
                        <NavigationMenuLink>Income</NavigationMenuLink>
                        <NavigationMenuLink>Net worth</NavigationMenuLink>
                    </NavigationMenuContent>
                </NavigationMenuItem>
                <NavigationMenuItem>
                    <NavigationMenuLink>Help</NavigationMenuLink>
                </NavigationMenuItem>
            </NavigationMenu>
        </Opened>
    );
}

function ImageViewerScene() {
    return (
        <div>
            <Button>Behind it</Button>
            <ImageViewer open onOpenChange={() => {}} src="/og.png" alt="Zen" />
        </div>
    );
}

function ColorPickerScene() {
    const swatches = [
        { label: 'Accent', value: '#7C5CFF' },
        { label: 'Teal', value: '#2bb3a3' },
        { label: 'Rose', value: '#ef5a7a' },
        { label: 'White', value: '#ffffff' },
        { label: 'Glass', value: '#ffffff40' },
    ];
    return (
        <Opened on=".open">
            <div className="relative h-full">
                <div className="absolute top-0 left-0 w-40">
                    <ColorPanel defaultValue="#2bb3a380" alpha swatches={swatches} className="w-40!" />
                </div>
                <div className="absolute -top-3 left-[166px] w-56">
                    <ColorPicker size="sm" defaultValue="#7c5cff" swatches={swatches} className="open" />
                </div>
            </div>
        </Opened>
    );
}

function IconPickerScene() {
    const icons = Object.entries({
        groceries: '🛒',
        dining: '🍽️',
        transport: '🚆',
        home: '🏠',
        bills: '💡',
        gifts: '🎁',
        health: '💊',
        fun: '🎬',
        travel: '✈️',
        books: '📚',
        pets: '🐾',
        settings: <Settings className="size-5" />,
    }).map(([value, icon]) => ({ value, label: value, icon }));
    return (
        <Opened on=".open">
            <div className="relative flex justify-center gap-3">
                <div className="absolute top-64 left-0 w-40">
                    <ColorPicker size="sm" />
                </div>
                <IconPicker label="Icon" icons={icons} />
                <IconPicker
                    label="Icon"
                    icons={icons}
                    defaultValue={{ icon: 'settings', color: 'teal' }}
                    className="open"
                />
                <IconPicker label="Icon" icons={icons} defaultValue={{ icon: 'groceries', color: 'orange' }} />
            </div>
        </Opened>
    );
}

function RepeatPickerScene() {
    return (
        <div className="flex flex-col gap-5">
            <RepeatPicker locale="en-US" start="2026-03-04" defaultValue={{ every: 1, unit: 'month', day: 5 }} />
            <RepeatPicker
                locale="en-GB"
                start="2026-03-04"
                defaultValue={{ every: 2, unit: 'week', weekdays: [1, 4] }}
            />
        </div>
    );
}

function CodeScene() {
    const code = 'const total = add(2, 3);\n// Prints it\nconsole.log("Total", total);';
    const parts: [string, string][] = [
        ['const', 'keyword'],
        ['add', 'entity'],
        ['2', 'class'],
        ['// Prints it', 'comment'],
        ['log', 'property'],
        ['"Total"', 'string'],
    ];
    const highlight = (text: string) => {
        let [html, rest] = ['', text];
        for (const [part, token] of parts) {
            const at = rest.indexOf(part);
            html += `${rest.slice(0, at)}<span style="color:var(--sh-${token})">${part}</span>`;
            rest = rest.slice(at + part.length);
        }
        return html + rest;
    };
    return (
        <div className="flex flex-col gap-4">
            <CodeBlock code={code} />
            <CodeBlock code={code} highlight={highlight} />
            <CodeBlock
                className="w-[300px]"
                code="npm install a-package-with-a-rather-long-name another-package-as-long-as-it"
            />
        </div>
    );
}

function FiltersScene() {
    const chip = (label: string) => (
        <FilterChip key={label} onRemove={() => {}}>
            {label}
        </FilterChip>
    );
    return (
        <div className="flex flex-col gap-5">
            <FilterBar onClear={() => {}}>
                {['Amount: $50–$500', 'Food', 'This month', 'Card ending 4242', 'Paid'].map(chip)}
            </FilterBar>
            <FilterBar onClear={() => {}}>{chip('Food')}</FilterBar>
            <FileDrop onFiles={() => {}}>
                <Search className="size-6" />
                Drop a CSV here, or click to choose one
            </FileDrop>
            <div className="flex gap-4 text-sm">
                <div className="w-[120px]">
                    <EditableCell editor={() => null}>$1,850.00</EditableCell>
                </div>
                <div className="w-[120px]">
                    <EditableCell editor={() => null} readOnly>
                        $42.00
                    </EditableCell>
                </div>
            </div>
        </div>
    );
}

const CONTENTS = [
    { id: 'install', label: 'Install' },
    { id: 'npm', label: 'From npm', depth: 2 as const },
    { id: 'use', label: 'Use it' },
];

function ToolbarScene() {
    return (
        <div className="flex flex-col gap-5">
            <div className="flex items-start gap-4">
                <Toolbar aria-label="Text">
                    <Button variant="ghost" size="icon-sm" aria-label="Search">
                        <Search className="size-4" />
                    </Button>
                    <ToolbarSeparator />
                    <ToggleGroup defaultValue="bold" aria-label="Style">
                        <ToggleGroupItem value="bold">Bold</ToggleGroupItem>
                        <ToggleGroupItem value="italic">Italic</ToggleGroupItem>
                    </ToggleGroup>
                    <ToolbarSeparator />
                    <Button variant="ghost" size="icon-sm" aria-label="Settings">
                        <Settings className="size-4" />
                    </Button>
                </Toolbar>
                <Toolbar aria-label="Side" orientation="vertical">
                    <Button variant="ghost" size="icon-sm" aria-label="Back">
                        <ArrowLeft className="size-4" />
                    </Button>
                    <ToolbarSeparator />
                    <Button variant="ghost" size="icon-sm" aria-label="Close">
                        <XMark className="size-4" />
                    </Button>
                </Toolbar>
            </div>
            <div className="flex items-start gap-6">
                <SideNav aria-label="Docs" className="w-[180px]">
                    <SideNavGroup title="Guide">
                        <SideNavLink href="#" active>
                            Getting started
                        </SideNavLink>
                        <SideNavLink href="#">Theming</SideNavLink>
                    </SideNavGroup>
                    <SideNavGroup title="More">
                        <SideNavLink href="#">Questions</SideNavLink>
                    </SideNavGroup>
                </SideNav>
                <TableOfContents items={CONTENTS} />
                <div className="text-sm">
                    <div id="install">Install</div>
                    <div id="npm">From npm</div>
                    <div id="use">Use it</div>
                </div>
            </div>
        </div>
    );
}

function PlayerScene() {
    return (
        <div className="relative h-[300px] [transform:translate(0)]">
            <PlayerBar aria-label="Now playing">
                <div className="size-10 flex-none rounded-[8px] bg-[#6b5bd2]" />
                <div className="flex-none text-sm">
                    <div>Night Drive</div>
                    <div>The Lanterns</div>
                </div>
                <Button size="icon" aria-label="Play">
                    <Play className="size-5" />
                </Button>
                <SeekBar currentTime={62} duration={187} onSeek={() => {}} className="flex-1" />
            </PlayerBar>
            <TabBar hideFrom={false}>
                <TabBarItem href="#" icon={<ChartIcon />} active>
                    Home
                </TabBarItem>
                <TabBarItem href="#" icon={<CalendarIcon />}>
                    Library
                </TabBarItem>
            </TabBar>
        </div>
    );
}

function TableScene() {
    const nothing = () => {};
    return (
        <div className="flex flex-col gap-4 p-4">
            <TableContainer>
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableSelectHead checked={false} indeterminate onSelect={nothing} />
                            <TableHead sortDirection="asc" onSort={nothing}>
                                Entry
                            </TableHead>
                            <TableHead>Category</TableHead>
                            <TableHead numeric onSort={nothing}>
                                Amount
                            </TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {[
                            ['Paycheck', 'Salary', '+$8,450', true],
                            ['Rent', 'Housing', '−$1,850', true],
                            ['Weekly shop', 'Groceries', '−$164', false],
                        ].map(([name, category, amount, monthly]) => (
                            <TableRow key={name as string} selected={name === 'Rent'}>
                                <TableSelectCell label="Select" checked={name === 'Rent'} onSelect={nothing} />
                                <TableCell className="font-medium">
                                    <span className="flex items-center gap-1">
                                        {name}
                                        {monthly && <Badge variant="outline">Monthly</Badge>}
                                    </span>
                                </TableCell>
                                <TableCell className="text-muted-foreground">{category}</TableCell>
                                <TableCell numeric>{amount}</TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                    <TableFooter>
                        <TableRow>
                            <TableFooterCell />
                            <TableFooterCell colSpan={2}>Total</TableFooterCell>
                            <TableFooterCell numeric>$6,436</TableFooterCell>
                        </TableRow>
                    </TableFooter>
                </Table>
            </TableContainer>
            <TableContainer>
                <Table>
                    <TableBody>
                        <TableRow>
                            <TableCell>
                                A cell with a good deal to say for itself, which takes more than one line
                            </TableCell>
                            <TableCell>Another with rather less to say, but still too much</TableCell>
                            <TableCell>Short</TableCell>
                        </TableRow>
                    </TableBody>
                </Table>
            </TableContainer>
        </div>
    );
}

function TableScrolledScene() {
    const scroller = useRef<HTMLDivElement>(null);
    useEffect(() => void scroller.current?.scrollTo(70, 55), []);
    const names = [
        'Rent',
        'Electricity',
        'Internet',
        'Groceries',
        'Eating out',
        'Coffee',
        'Takeaway',
        'Transport',
        'Insurance',
        'Gifts',
    ];
    const amounts = (plus: number) => Array.from({ length: 6 }, (_, i) => `$${1000 + plus * 37 + i * 111}.00`);
    return (
        <div className="p-4">
            <TableContainer ref={scroller} className="max-h-[280px]">
                <Table>
                    <TableHeader>
                        <TableRow>
                            <TableHead sticky="start">Item</TableHead>
                            {['January', 'February', 'March', 'April', 'May', 'June'].map((m) => (
                                <TableHead key={m} numeric>
                                    {m}
                                </TableHead>
                            ))}
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {names.map((name, n) => (
                            <TableRow key={name} selected={name === 'Groceries'}>
                                <TableCell sticky="start">{name}</TableCell>
                                {amounts(n).map((a) => (
                                    <TableCell key={a} numeric>
                                        {a}
                                    </TableCell>
                                ))}
                            </TableRow>
                        ))}
                    </TableBody>
                    <TableFooter>
                        <TableRow>
                            <TableFooterCell sticky="start">Balance</TableFooterCell>
                            {amounts(20).map((a) => (
                                <TableFooterCell key={a} numeric>
                                    {a}
                                </TableFooterCell>
                            ))}
                        </TableRow>
                    </TableFooter>
                </Table>
            </TableContainer>
        </div>
    );
}

interface PlanItem {
    name: string;
    amount: string;
    children?: PlanItem[];
}

const PLAN: PlanItem[] = [
    {
        name: 'Home',
        amount: '$1,952',
        children: [
            { name: 'Rent', amount: '$1,800' },
            {
                name: 'Utilities',
                amount: '$152',
                children: [
                    { name: 'Electricity', amount: '$92' },
                    { name: 'Internet', amount: '$60' },
                ],
            },
        ],
    },
    { name: 'Savings', amount: '$400' },
];

function TreeScene() {
    const tree = useTree({ items: PLAN, getKey: (i) => i.name, getChildren: (i) => i.children });
    return (
        <div className="p-4">
            <TableContainer>
                <Table {...tree.tableProps}>
                    <TableHeader>
                        <TableRow>
                            <TableHead>Item</TableHead>
                            <TableHead numeric>October</TableHead>
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {tree.rows.map((row) => (
                            <TreeRow key={row.key} row={row} tree={tree}>
                                <TreeCell>
                                    <TreeLabel row={row} tree={tree}>
                                        {row.item.name}
                                    </TreeLabel>
                                </TreeCell>
                                <TreeCell numeric>{row.item.amount}</TreeCell>
                            </TreeRow>
                        ))}
                    </TableBody>
                </Table>
            </TableContainer>
        </div>
    );
}

function ResizableScene() {
    return (
        <div className="flex flex-col gap-4 p-4">
            <ResizablePanelGroup className="border-tint/10 h-40 rounded-xl border">
                <ResizablePanel defaultSize={30} minSize={20} maxSize={50}>
                    <div className="p-4 text-sm">Accounts</div>
                </ResizablePanel>
                <ResizableHandle />
                <ResizablePanel>
                    <ResizablePanelGroup orientation="vertical">
                        <ResizablePanel defaultSize={65}>
                            <div className="flex h-full items-center justify-center text-sm">Transactions</div>
                        </ResizablePanel>
                        <ResizableHandle />
                        <ResizablePanel>
                            <div className="flex h-full items-center justify-center text-sm">Details</div>
                        </ResizablePanel>
                    </ResizablePanelGroup>
                </ResizablePanel>
            </ResizablePanelGroup>
            <SortableList value={['Rent', 'Groceries', 'Transport']} onValueChange={() => {}} className="gap-1">
                {['Rent', 'Groceries', 'Transport'].map((name) => (
                    <SortableItem key={name} id={name}>
                        <div className="border-tint/[0.07] flex items-center gap-2 rounded-xl border p-1 text-sm">
                            <SortableHandle id={name} label={name} />
                            {name}
                        </div>
                    </SortableItem>
                ))}
            </SortableList>
        </div>
    );
}

function TableSwipeScene() {
    const row = useRef<HTMLTableRowElement>(null);
    useEffect(() => {
        const tray = row.current!.querySelector<HTMLElement>('.zen__swipe-actions > div')!;
        row.current!.style.setProperty('--zen-row-swipe', `${tray.offsetWidth}px`);
    }, []);
    return (
        <TableContainer label="Entries">
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead>Entry</TableHead>
                        <TableHead numeric>Amount</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    <TableRow>
                        <TableCell>Train pass</TableCell>
                        <TableCell numeric>−$92</TableCell>
                    </TableRow>
                    <TableSwipeRow
                        ref={row}
                        actions={
                            <>
                                <TableSwipeAction>Edit</TableSwipeAction>
                                <TableSwipeAction tone="negative">Delete</TableSwipeAction>
                            </>
                        }
                    >
                        <TableCell>Weekly shop</TableCell>
                        <TableCell numeric>−$165</TableCell>
                    </TableSwipeRow>
                    <TableRow>
                        <TableCell>Dinner with Sam</TableCell>
                        <TableCell numeric>−$78</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </TableContainer>
    );
}

function CarouselScene() {
    const content = useRef<HTMLDivElement>(null);
    useEffect(() => {
        void content.current!.scrollTo({ left: 1000, behavior: 'instant' });
    }, []);
    const slide = (name: string) => (
        <CarouselItem key={name} className="basis-[132px]">
            <div className="bg-tint/[0.05] flex h-28 flex-col justify-end rounded-xl p-4 text-sm">{name}</div>
        </CarouselItem>
    );
    return (
        <div className="flex flex-col gap-6">
            <Carousel aria-label="Goals" className="w-96">
                <CarouselContent>
                    {['Emergency fund', 'New laptop'].map((name) => (
                        <CarouselItem key={name}>
                            <Card>{name}</Card>
                        </CarouselItem>
                    ))}
                </CarouselContent>
                <CarouselControls>
                    <CarouselPrevious />
                    <CarouselDots />
                    <CarouselNext />
                </CarouselControls>
            </Carousel>
            <Carousel aria-label="Categories">
                <CarouselContent ref={content} className="gap-3">
                    {['Groceries', 'Rent', 'Transport', 'Eating out', 'Health'].map(slide)}
                </CarouselContent>
                <CarouselControls>
                    <CarouselPrevious />
                    <CarouselDots />
                    <CarouselNext />
                </CarouselControls>
            </Carousel>
        </div>
    );
}

function CalendarHeatmapScene() {
    const spent = {
        '2026-09-01': 1850,
        '2026-09-03': 38,
        '2026-09-05': 25,
        '2026-09-06': 78,
        '2026-09-12': 164,
        '2026-09-13': 991,
        '2026-09-20': 612,
        '2026-09-26': 64,
    } as const;
    return (
        <div className="flex items-start gap-4">
            <CalendarHeatmap
                month="2026-09"
                values={spent}
                locale="en-US"
                selected="2026-09-12"
                onSelectedChange={() => {}}
                className="w-[260px]!"
            />
            <CalendarHeatmap month="2026-09" values={spent} locale="en-IN" className="w-[172px]!" />
        </div>
    );
}

function ChartScene() {
    const months = ['Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec', 'Jan'];
    const balance = [4.2, 5.1, 3.8, 4.6, 6.2, 7.1, 6.4, 7.9, 8.8, 7.6].map((v, i) => ({
        month: months[i],
        past: i <= 5 ? v * 1000 : null,
        next: i >= 5 ? v * 1000 : null,
    }));
    const spending = [610, 740, 580, 1030, 660, 710, 690, 800];
    const cashflow = [920, 920, 980, 980, 980, 1120, 1120, 1120].map((income, i) => ({
        month: months[i],
        income,
        spending: spending[i],
        net: income - spending[i],
    }));
    return (
        <div className="flex flex-col gap-4">
            <Chart data={balance} x="month" label="Balance over time" height={140}>
                <ChartArea dataKey="past" label="Balance" color="oklch(var(--glow))" />
                <ChartArea dataKey="next" label="Projected" color="oklch(var(--glow-2))" dashed />
                <ChartReference x="Sep" label="Today" />
            </Chart>
            <Chart data={cashflow} x="month" label="Income and spending" height={140}>
                <ChartBar dataKey="income" label="Income" dim={(_, i) => i > 5} dimLabel="Planned" />
                <ChartBar dataKey="spending" label="Spending" dim={(_, i) => i > 5} />
                <ChartLine dataKey="net" label="Net" color="var(--chart-3)" />
                <ChartReference y={0} tone="negative" />
            </Chart>
        </div>
    );
}

function DonutScene() {
    const parts = [
        { key: 'home', label: 'Home', value: 280 },
        { key: 'food', label: 'Food', value: 145 },
        { key: 'travel', label: 'Travel', value: 92 },
        { key: 'fun', label: 'Fun', value: 61 },
        { key: 'tips', label: 'Tips', value: 2 },
    ];
    const money = (v: number) => `$${v}`;
    return (
        <div className="flex flex-col gap-4">
            <div className="flex items-start gap-6">
                <DonutChart items={parts} label="Spending by category" formatValue={money}>
                    <div className="text-lg font-semibold">$580</div>
                </DonutChart>
                <DonutChart
                    items={parts}
                    label="The same, in the theme's colours"
                    palette="glow"
                    thickness={0.5}
                    size={140}
                />
            </div>
            <AllocationBar items={parts} label="Income" formatValue={money} />
        </div>
    );
}

function CanvasScene() {
    const card = 'glass text-muted-foreground grid place-items-center rounded-lg text-sm';
    return (
        <div className="flex flex-col gap-4">
            <Canvas
                aria-label="Layout"
                width={360}
                height={140}
                scale="fit"
                selected={['b']}
                onItemsChange={() => {}}
                items={[
                    { id: 'a', x: 20, y: 16, w: 120, h: 56 },
                    { id: 'b', x: 190, y: 40, w: 100, h: 70 },
                    { id: 'c', x: 306, y: 16, w: 40, h: 40 },
                ]}
            >
                <CanvasItem id="a" label="20, 16" className={card}>
                    20, 16
                </CanvasItem>
                <CanvasItem id="b" label="Selected" className={card}>
                    Selected
                </CanvasItem>
                <CanvasItem id="c" label="Dot">
                    <div className="bg-primary size-full rounded-full" />
                </CanvasItem>
            </Canvas>
            <Canvas
                aria-label="Pair"
                width={448}
                height={120}
                selected={['d', 'e']}
                onItemsChange={() => {}}
                items={[
                    { id: 'd', x: 16, y: 16, w: 120, h: 40 },
                    { id: 'e', x: 200, y: 30, w: 90, h: 60 },
                    { id: 'f', x: 330, y: 60, w: 90, h: 40 },
                ]}
            >
                <CanvasItem id="d" label="Several" className={card}>
                    Several
                </CanvasItem>
                <CanvasItem id="e" label="Together" className={card}>
                    Together
                </CanvasItem>
                <CanvasItem id="f" label="Alone" className={card}>
                    Alone
                </CanvasItem>
            </Canvas>
        </div>
    );
}

// The page background, filling the scene.
const backdrop = (topoSrc?: string) => () => (
    <div style={{ position: 'relative', height: '100%' }}>
        <Backdrop topoSrc={topoSrc} style={{ position: 'absolute' }} />
    </div>
);

export const FIXTURES: Record<string, () => ReactNode> = {
    glass: Glass,
    radial: Radial,
    effects: Effects,
    motion: Motion,
    dots: backdrop(),
    contours: backdrop(topo),
    colors: Colors,
    borders: Borders,
    shadows: Shadows,
    gradients: Gradients,
    text: Text,
    buttons: Buttons,
    labels: Labels,
    cards: Cards,
    notices: Notices,
    empty: Empty,
    heading: Heading,
    people: People,
    measures: Measures,
    choices: Choices,
    groups: Groups,
    tabs: TabScene,
    tabbar: BarScene,
    steps: Steps,
    folds: Folds,
    sliders: Sliders,
    fields: Fields,
    entries: Entries,
    popups: Popups,
    menus: Menus,
    selects: Selects,
    combobox: ComboboxOpen,
    header: Bar,
    canvas: CanvasScene,
    donut: DonutScene,
    chart: ChartScene,
    'calendar-heatmap': CalendarHeatmapScene,
    carousel: CarouselScene,
    'table-swipe': TableSwipeScene,
    resizable: ResizableScene,
    tree: TreeScene,
    'table-scrolled': TableScrolledScene,
    table: TableScene,
    player: PlayerScene,
    toolbar: ToolbarScene,
    filters: FiltersScene,
    code: CodeScene,
    'repeat-picker': RepeatPickerScene,
    'icon-picker': IconPickerScene,
    'color-picker': ColorPickerScene,
    'image-viewer': ImageViewerScene,
    'navigation-menu': NavigationMenuScene,
    toasts: ToastsScene,
    'confirm-dialog': ConfirmDialogScene,
    'command-palette': CommandPaletteScene,
    sheet: SheetScene,
    dialog: DialogScene,
    money: MoneyScene,
    'month-picker': MonthPickerScene,
    'date-picker': DatePickerScene,
    calendar: CalendarScene,
};
