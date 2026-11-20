// @vitest-environment node
import { renderToString } from 'react-dom/server';

import {
    Menu,
    MenuContent,
    MenuItem,
    MenuTrigger,
    SegmentedItem,
    SelectItem,
    AnimatedNumber,
    Avatar,
    Backdrop,
    Badge,
    Button,
    Card,
    CardHeader,
    CardTitle,
    CodeBlock,
    Collapse,
    ConfirmDialog,
    Dialog,
    Combobox,
    ComboboxList,
    ComboboxPopup,
    ComboboxSearch,
    ComboboxTrigger,
    EditableCell,
    Field,
    Header,
    Input,
    InputGroup,
    InputGroupAddon,
    InputGroupInput,
    Marquee,
    Meter,
    MoneyInput,
    MonthPicker,
    ColorPicker,
    Canvas,
    CanvasItem,
    ColorPanel,
    Pill,
    PillIndicator,
    Pills,
    PageHeader,
    Popover,
    PopoverContent,
    PopoverTrigger,
    ProgressRing,
    Segmented,
    Select,
    SideNav,
    Slider,
    SideNavGroup,
    SideNavLink,
    Skeleton,
    Spinner,
    Stat,
    Tab,
    TabBar,
    TabBarItem,
    Table,
    TableBody,
    TableCell,
    TableOfContents,
    TableContainer,
    TableRow,
    TreeCell,
    TreeLabel,
    TreeRow,
    useTree,
    TabList,
    TabPanel,
    Tabs,
    Textarea,
    PlayerBar,
    SeekBar,
    ThemeScript,
    ThemeToggle,
    ToastProvider,
    Toggle,
    Tooltip,
    TooltipContent,
    TooltipTrigger,
} from '.';

const items = [
    { key: '1', text: 'One' },
    { key: '2', text: 'Two' },
];

const components = {
    Badge: <Badge>badge</Badge>,
    Button: <Button>button</Button>,
    Collapse: <Collapse items={['a', 'b']}>{(item) => <span key={item}>{item}</span>}</Collapse>,
    'Combobox (single)': (
        <Combobox items={items} value="1" onValueChange={() => {}}>
            <ComboboxTrigger />
            <ComboboxPopup>
                <ComboboxSearch />
                <ComboboxList />
            </ComboboxPopup>
        </Combobox>
    ),
    'Combobox (multiple)': (
        <Combobox multiple items={items} value={['1', '2']} onValueChange={() => {}}>
            <ComboboxTrigger />
            <ComboboxPopup>
                <ComboboxSearch />
                <ComboboxList />
            </ComboboxPopup>
        </Combobox>
    ),
    Input: <Input />,
    Popover: (
        <Popover>
            <PopoverTrigger>trigger</PopoverTrigger>
            <PopoverContent>content</PopoverContent>
        </Popover>
    ),
    Tooltip: (
        <Tooltip>
            <TooltipTrigger>trigger</TooltipTrigger>
            <TooltipContent>hint</TooltipContent>
        </Tooltip>
    ),
    Textarea: <Textarea />,
    PlayerBar: <PlayerBar aria-label="Now playing">Song</PlayerBar>,
    SeekBar: <SeekBar currentTime={42} duration={187} buffered={90} onSeek={() => {}} />,
    Toggle: <Toggle />,
    Menu: (
        <Menu>
            <MenuTrigger aria-label="Actions">⋯</MenuTrigger>
            <MenuContent>
                <MenuItem>Edit</MenuItem>
            </MenuContent>
        </Menu>
    ),
    Backdrop: <Backdrop />,
    Pills: (
        <nav aria-label="Main">
            <Pills>
                <PillIndicator />
                <Pill href="/" active>
                    Home
                </Pill>
            </Pills>
        </nav>
    ),
    Card: (
        <Card>
            <CardHeader>
                <CardTitle>Title</CardTitle>
            </CardHeader>
            body
        </Card>
    ),
    ConfirmDialog: <ConfirmDialog open onOpenChange={() => {}} title="Sure?" confirmLabel="Yes" onConfirm={() => {}} />,
    Dialog: <Dialog onOpenChange={() => {}} open title="Title" />,
    ProgressRing: <ProgressRing value={0.5} label="Progress" />,
    Segmented: (
        <Segmented label="Pick" value="a" onValueChange={() => {}}>
            <SegmentedItem value="a">A</SegmentedItem>
        </Segmented>
    ),
    Skeleton: <Skeleton />,
    Spinner: <Spinner />,
    Stat: <Stat label="Net" value="1" />,
    Tabs: (
        <Tabs defaultValue="a">
            <TabList>
                <Tab value="a">A</Tab>
            </TabList>
            <TabPanel value="a">panel</TabPanel>
        </Tabs>
    ),
    ToastProvider: <ToastProvider>app</ToastProvider>,
    Select: (
        <Select aria-label="x" value="a" onValueChange={() => {}}>
            <SelectItem value="a">A</SelectItem>
        </Select>
    ),
    MonthPicker: <MonthPicker aria-label="x" value="2026-09" onValueChange={() => {}} locale="en-US" />,
    Canvas: (
        <Canvas
            aria-label="x"
            width={100}
            height={50}
            items={[{ id: 'a', x: 1, y: 2, w: 10, h: 10 }]}
            selected={['a']}
            onItemsChange={() => {}}
        >
            <CanvasItem id="a" label="A" />
        </Canvas>
    ),
    CanvasFit: <Canvas aria-label="x" width={100} height={50} scale="fit" items={[]} onItemsChange={() => {}} />,
    ColorPicker: <ColorPicker aria-label="x" value="#7c5cff" onValueChange={() => {}} />,
    ColorPanel: (
        <ColorPanel value="#7c5cff80" onValueChange={() => {}} alpha swatches={[{ label: 'x', value: '#fff' }]} />
    ),
    AnimatedNumber: <AnimatedNumber value={42} />,
    Avatar: <Avatar name="Rin" />,
    Field: (
        <Field label="Name" hint="Hint">
            <input />
        </Field>
    ),
    Marquee: <Marquee>A long title</Marquee>,
    Meter: <Meter value={5} max={10} label="Meter" />,
    Slider: <Slider aria-label="x" value={5} onValueChange={() => {}} />,
    TabBar: (
        <TabBar>
            <TabBarItem href="/" active>
                Home
            </TabBarItem>
        </TabBar>
    ),
    CodeBlock: <CodeBlock code="const a = 1;" />,
    InputGroup: (
        <InputGroup>
            <InputGroupAddon>$</InputGroupAddon>
            <InputGroupInput />
        </InputGroup>
    ),
    MoneyInput: <MoneyInput value={15200000} onValueChange={() => {}} currency="INR" locale="en-IN" />,
    Header: <Header>Zen</Header>,
    PageHeader: <PageHeader title="Title" lead="Lead" />,
    SideNav: (
        <SideNav aria-label="Docs">
            <SideNavGroup title="Group">
                <SideNavLink href="/" active>
                    Home
                </SideNavLink>
            </SideNavGroup>
        </SideNav>
    ),
    Table: (
        <TableContainer label="Table">
            <Table>
                <TableBody>
                    <TableRow>
                        <TableCell>cell</TableCell>
                    </TableRow>
                </TableBody>
            </Table>
        </TableContainer>
    ),
    TreeTable: <TreeTable />,
    EditableCell: <EditableCell editor={() => null}>₹1</EditableCell>,
    TableOfContents: <TableOfContents items={[{ id: 'a', label: 'A' }]} />,
    ThemeScript: <ThemeScript />,
    ThemeToggle: <ThemeToggle />,
};

function TreeTable() {
    const tree = useTree({
        items: [{ id: 'a', children: [{ id: 'b' }] }],
        getKey: (n) => n.id,
        getChildren: (n: { id: string; children?: { id: string }[] }) => n.children,
    });
    return (
        <Table>
            <TableBody>
                {tree.rows.map((row) => (
                    <TreeRow key={row.key} row={row} tree={tree}>
                        <TreeCell>
                            <TreeLabel row={row} tree={tree}>
                                {row.key}
                            </TreeLabel>
                        </TreeCell>
                    </TreeRow>
                ))}
            </TableBody>
        </Table>
    );
}

describe('server rendering', () => {
    it('runs without browser globals', () => {
        expect(typeof window).toBe('undefined');
        expect(typeof document).toBe('undefined');
    });

    it.each(Object.entries(components))('%s renders to a string', (_, element) => {
        expect(() => renderToString(element)).not.toThrow();
    });
});
