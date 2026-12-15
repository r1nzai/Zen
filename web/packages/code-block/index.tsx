import { useMessages } from '@zen/locale-provider';
import { cx } from '@zen/utils/cx';
import { useCopyToClipboard } from '@zen/utils/useCopyToClipboard';
import { ComponentProps, useEffect, useRef, useState } from 'react';

/**
 * Code on a glass panel whose edge catches the pointer light, with a copy
 * button. Give it a max height (className) and the code scrolls inside. Zen ships no highlighter: pass `highlight` (code → HTML string, e.g.
 * sugar-high's `highlight`) for colours.
 */
export default function CodeBlock({
    code,
    language,
    highlight,
    copyable = true,
    variant = 'glass',
    className,
    ...rest
}: CodeBlockProps) {
    const m = useMessages();
    const text = code.trim();
    const { copy, copied } = useCopyToClipboard();
    // While it scrolls, keyboards need to reach it to scroll it too.
    const pre = useRef<HTMLPreElement>(null);
    const [scrolls, setScrolls] = useState(false);
    useEffect(() => {
        const el = pre.current;
        if (!el || typeof ResizeObserver === 'undefined') return;
        const check = () => setScrolls(el.scrollWidth > el.clientWidth || el.scrollHeight > el.clientHeight);
        const observer = new ResizeObserver(check);
        observer.observe(el);
        // A font loading widens the code without resizing the box.
        document.fonts?.addEventListener('loadingdone', check);
        return () => {
            observer.disconnect();
            document.fonts?.removeEventListener('loadingdone', check);
        };
    }, [text]);

    return (
        <div
            className={cx(
                'zen__code-block group/code relative flex flex-col',
                variant === 'glass' && 'glass glow-edge overflow-hidden rounded-xl',
                className,
            )}
            data-language={language}
            {...rest}
        >
            <pre
                ref={pre}
                tabIndex={scrolls ? 0 : undefined}
                dir="ltr"
                className="text-foreground focus-ring m-0! min-h-0 overflow-auto rounded-none! bg-transparent! p-5! font-mono text-[13px]! leading-6 font-normal! outline-hidden focus-visible:ring-inset"
            >
                {highlight ? (
                    <code
                        className="bg-transparent! p-0! text-inherit!"
                        dangerouslySetInnerHTML={{ __html: highlight(text, language) }}
                    />
                ) : (
                    <code className="bg-transparent! p-0! text-inherit!">{text}</code>
                )}
            </pre>
            {copyable && (
                <button
                    type="button"
                    onClick={() => copy(text)}
                    className={cx(
                        'zen__code-copy inline-flex items-center justify-center text-muted-foreground hover:bg-tint/[0.07] hover:text-foreground absolute top-2.5 end-2.5 cursor-pointer rounded-lg px-2.5 py-1 text-xs font-medium outline-hidden transition-[opacity,background-color,color] focus-ring',
                        'opacity-0 group-hover/code:opacity-100 focus-visible:opacity-100 pointer-coarse:min-h-11 pointer-coarse:min-w-11 [@media(hover:none)]:bg-card/90 [@media(hover:none)]:opacity-100',
                        copied && 'text-primary opacity-100',
                    )}
                >
                    {copied ? m.copied : m.copy}
                </button>
            )}
        </div>
    );
}

export interface CodeBlockProps extends Omit<ComponentProps<'div'>, 'children'> {
    code: string;
    /** Passed to `highlight`, and set as data-language. */
    language?: string;
    /** Turns the code into HTML with coloured tokens. Without it, plain text. */
    highlight?: (code: string, language?: string) => string;
    /** Show the copy button (on hover and focus). */
    copyable?: boolean;
    /** `glass` (default): its own lit glass panel. `plain`: no surface, for code inside a card or panel. */
    variant?: 'glass' | 'plain';
}
