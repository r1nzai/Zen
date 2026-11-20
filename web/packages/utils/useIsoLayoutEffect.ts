import { useEffect, useLayoutEffect } from 'react';

/** useLayoutEffect in the browser; on the server, where it can't run, useEffect without React's warning. */
export const useIsoLayoutEffect = typeof window === 'undefined' ? useEffect : useLayoutEffect;
