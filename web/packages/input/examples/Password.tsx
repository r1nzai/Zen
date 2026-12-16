import { Input } from '@rinzai/zen';

export default function Password() {
    return (
        <div className="flex w-72 flex-col gap-3">
            <Input aria-label="Email" type="email" autoComplete="email" placeholder="you@example.com" />
            <Input aria-label="Password" type="password" autoComplete="current-password" placeholder="Password" />
        </div>
    );
}
