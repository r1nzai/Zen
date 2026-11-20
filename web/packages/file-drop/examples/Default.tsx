import { accepts, FileDrop } from '@rinzai/zen';
import { useState } from 'react';

const ACCEPT = '.csv,.xlsx';

/** A bank statement to import: CSV or Excel, one at a time. What it won't take, it says why. */
export default function Default() {
    const [file, setFile] = useState<File>();
    const [refused, setRefused] = useState<string>();
    return (
        <FileDrop
            accept={ACCEPT}
            onFiles={([f]) => {
                setFile(f);
                setRefused(undefined);
            }}
            onReject={(files) =>
                setRefused(
                    files.every((f) => accepts(f, ACCEPT))
                        ? 'One at a time: took the first'
                        : 'Only CSV or Excel files',
                )
            }
            className="w-full max-w-md"
        >
            <span className="text-foreground font-medium">{file ? file.name : 'Drop a statement here'}</span>
            <span className="text-xs">
                {refused ??
                    (file ? `${Math.ceil(file.size / 1024)} KB · choose another` : 'CSV or Excel, or click to choose')}
            </span>
        </FileDrop>
    );
}
