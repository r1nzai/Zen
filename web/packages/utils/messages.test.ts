import { readFileSync } from 'node:fs';

import { ENGLISH } from './messages';

describe('messages', () => {
    it('has the same words as Kotlin’s Messages, besides the sort states only Kotlin announces', () => {
        const kotlin = readFileSync('../kotlin/zen/src/commonMain/kotlin/dev/rinzai/zen/Messages.kt', 'utf8');
        const kotlinKeys = [...kotlin.matchAll(/^ {4}open (?:val|fun) (\w+)/gm)]
            .map(([, key]) => key)
            .filter((key) => key !== 'sortedAscending' && key !== 'sortedDescending');
        expect(kotlinKeys.toSorted()).toEqual(Object.keys(ENGLISH).toSorted());
    });
});
