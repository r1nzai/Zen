import { Button, Tooltip, TooltipContent, TooltipTrigger } from '@rinzai/zen';
import ArrowPath from '@zen/icons/arrow-path';
import Calendar from '@zen/icons/calendar';
import Flag from '@zen/icons/flag';
import Heart from '@zen/icons/heart';
import Lock from '@zen/icons/lock';
import Search from '@zen/icons/search';

const ACTIONS = [
    { label: 'Search', icon: Search },
    { label: 'Refresh', icon: ArrowPath },
    { label: 'Add to favourites', icon: Heart },
    { label: 'Flag', icon: Flag },
    { label: 'Remind me next week', icon: Calendar },
    { label: 'Lock', icon: Lock },
];

/**
 * Rest on one icon and its name shows; move along the row and the same tooltip goes with you, with
 * no second wait. Nothing wraps them: a page has one tooltip.
 */
export default function Toolbar() {
    return (
        <div role="toolbar" aria-label="Actions" className="flex gap-1">
            {ACTIONS.map(({ label, icon: Icon }) => (
                <Tooltip key={label}>
                    <TooltipTrigger asChild aria-describedby={undefined}>
                        <Button variant="ghost" size="icon" aria-label={label}>
                            <Icon />
                        </Button>
                    </TooltipTrigger>
                    <TooltipContent>{label}</TooltipContent>
                </Tooltip>
            ))}
        </div>
    );
}
