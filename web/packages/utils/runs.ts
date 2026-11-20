/** Runs of consecutive items: a null (no value) breaks them, as a gap in a line. */
export function runs<T>(items: (T | null)[]): T[][] {
    const out: T[][] = [];
    let run: T[] = [];
    for (const item of items) {
        if (item !== null) run.push(item);
        else if (run.length) {
            out.push(run);
            run = [];
        }
    }
    if (run.length) out.push(run);
    return out;
}
