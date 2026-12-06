// Generated from tokens/ by scripts/generate.mjs; don't edit.

/** The first day of the week (0 for Sunday … 6) in each region where it isn't Monday, as CLDR has it. */
export const REGION_FIRST_DAYS: ReadonlyMap<string, number> = new Map(
    Object.entries({
        0: 'AG AS BD BR BS BT BW BZ CA CO DM DO ET GT GU HK HN ID IL IN IS JM JP KE KH KR LA MH MM MO MT MX MZ NI NP PA PE PH PK PR PT PY SA SG SV TH TT TW UM US VE VI WS YE ZA ZW',
        5: 'MV',
        6: 'AF BH DJ DZ EG IQ IR JO KW LY OM QA SD SY',
    }).flatMap(([day, regions]) => regions.split(' ').map((region) => [region, Number(day)] as const)),
);
