// Building an Intl formatter costs tens of microseconds; formatting with one, well under one. Each
// locale and set of options is built once.
const cache = new Map<string, Intl.NumberFormat | Intl.DateTimeFormat | Intl.ListFormat>();

function cached<T extends Intl.NumberFormat | Intl.DateTimeFormat | Intl.ListFormat>(
    kind: string,
    locale: string,
    options: object | undefined,
    make: () => T,
): T {
    const key = `${kind} ${locale} ${options ? JSON.stringify(options) : ''}`;
    let format = cache.get(key) as T | undefined;
    if (!format) cache.set(key, (format = make()));
    return format;
}

/** `new Intl.NumberFormat(locale, options)`, built once for each locale and options. */
export const numberFormat = (locale: string, options?: Intl.NumberFormatOptions) =>
    cached('number', locale, options, () => new Intl.NumberFormat(locale, options));

/** `new Intl.DateTimeFormat(locale, options)`, built once for each locale and options. */
export const dateTimeFormat = (locale: string, options?: Intl.DateTimeFormatOptions) =>
    cached('date', locale, options, () => new Intl.DateTimeFormat(locale, options));

/** `new Intl.ListFormat(locale, options)`, built once for each locale and options. */
export const listFormat = (locale: string, options?: Intl.ListFormatOptions) =>
    cached('list', locale, options, () => new Intl.ListFormat(locale, options));
