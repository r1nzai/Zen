import { useMessages } from '@zen/locale-provider';
import Button from '@zen/button';
import Spinner from '@zen/spinner';
import { cx } from '@zen/utils/cx';
import { useMergedRefs } from '@zen/utils/refs';
import { ComponentProps, useEffect, useRef } from 'react';

/**
 * The end of a long list that has more: a "Load more" button, which also
 * presses itself when it scrolls into view (`auto`, default). While `loading`
 * it shows a spinner and won't ask again; once there's nothing left
 * (`hasMore` false) it's gone. When the last load `failed`, it says so and
 * waits to be pressed. Put it after the list, or in a table's last row.
 */
export default function LoadMore({
    onLoadMore,
    hasMore,
    loading = false,
    failed = false,
    auto = true,
    label: labelProp,
    loadingLabel: loadingLabelProp,
    className,
    ref: refProp,
    ...rest
}: LoadMoreProps) {
    const m = useMessages();
    const label = labelProp ?? m.loadMore;
    const loadingLabel = loadingLabelProp ?? m.loadingMore;
    const ref = useRef<HTMLDivElement>(null);
    const merged = useMergedRefs(ref, refProp);
    const load = useRef(onLoadMore);
    useEffect(() => {
        load.current = onLoadMore;
    });
    // Watched afresh after each load, so a page too short to scroll keeps filling.
    useEffect(() => {
        const el = ref.current;
        if (!auto || !hasMore || loading || failed || !el || typeof IntersectionObserver === 'undefined') return;
        const observer = new IntersectionObserver((entries) => {
            if (entries.some((e) => e.isIntersecting)) {
                observer.disconnect();
                load.current();
            }
        });
        observer.observe(el);
        return () => observer.disconnect();
    }, [auto, hasMore, loading, failed]);

    if (!hasMore) return null;
    return (
        <div
            {...rest}
            ref={merged}
            className={cx('zen__load-more flex items-center justify-center gap-2 py-3', className)}
        >
            <span role="status" className="text-destructive text-sm empty:hidden">
                {failed && !loading ? m.loadMoreFailed : null}
            </span>
            <Button variant="ghost" size="sm" aria-busy={loading} disabled={loading} onClick={() => onLoadMore()}>
                {loading ? (
                    <>
                        <Spinner className="size-3.5" />
                        {loadingLabel}
                    </>
                ) : failed ? (
                    m.tryAgain
                ) : (
                    label
                )}
            </Button>
        </div>
    );
}

/** Other props (data-*, an id) go on the row around the button. */
export interface LoadMoreProps extends Omit<ComponentProps<'div'>, 'children'> {
    onLoadMore: () => void;
    hasMore: boolean;
    /** While true, it shows a spinner and won't ask for more. */
    loading?: boolean;
    /** The last load failed: it says so, and loads again only when pressed. */
    failed?: boolean;
    /** Load when it scrolls into view, not only on press (default true). */
    auto?: boolean;
    label?: string;
    loadingLabel?: string;
    className?: string;
}
