import { flattenTree } from './tree';

interface Account {
    name: string;
    sub?: Account[];
}

const ACCOUNTS: Account[] = [
    { name: 'Cash', sub: [{ name: 'Wallet' }, { name: 'Jar' }] },
    { name: 'Bank', sub: [] },
];

describe('flattenTree', () => {
    it('gives each shown row its key, depth, parent, place among its siblings, and whether it has children open', () => {
        const rows = flattenTree(ACCOUNTS, { getKey: (a) => a.name, getChildren: (a) => a.sub });
        expect(rows.map(({ item, ...row }) => [item.name, row])).toEqual([
            [
                'Cash',
                { key: 'Cash', depth: 0, parentKey: null, hasChildren: true, expanded: true, position: 1, siblings: 2 },
            ],
            [
                'Wallet',
                {
                    key: 'Wallet',
                    depth: 1,
                    parentKey: 'Cash',
                    hasChildren: false,
                    expanded: false,
                    position: 1,
                    siblings: 2,
                },
            ],
            [
                'Jar',
                {
                    key: 'Jar',
                    depth: 1,
                    parentKey: 'Cash',
                    hasChildren: false,
                    expanded: false,
                    position: 2,
                    siblings: 2,
                },
            ],
            [
                'Bank',
                {
                    key: 'Bank',
                    depth: 0,
                    parentKey: null,
                    hasChildren: false,
                    expanded: false,
                    position: 2,
                    siblings: 2,
                },
            ],
        ]);
    });

    it('skips what is under a closed row; nodes with an id and children need no readers', () => {
        const closed = flattenTree(ACCOUNTS, {
            getKey: (a) => a.name,
            getChildren: (a) => a.sub,
            isExpanded: (key) => key !== 'Cash',
        });
        expect(closed.map((r) => [r.key, r.expanded])).toEqual([
            ['Cash', false],
            ['Bank', false],
        ]);
        expect(flattenTree([{ id: 'a', children: [{ id: 'b' }] }]).map((r) => r.key)).toEqual(['a', 'b']);
    });
});
