import { useRef, useState } from 'react';

interface Props {
    label: string;
    onUploaded: (url: string) => void;
}

const button = 'rounded-md border border-stone-300 bg-white px-3 py-1.5 text-sm hover:bg-stone-100 disabled:opacity-50';

function xsrfToken(): string {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

async function upload(file: File): Promise<string> {
    const body = new FormData();
    body.append('image', file);

    const response = await fetch('/dashboard/uploads', {
        method: 'POST',
        headers: { Accept: 'application/json', 'X-XSRF-TOKEN': xsrfToken() },
        credentials: 'same-origin',
        body,
    });
    const json = await response.json().catch(() => ({}));

    if (!response.ok) {
        throw new Error(json.errors?.image?.[0] ?? json.message ?? `Upload failed (${response.status}).`);
    }

    return json.url;
}

export default function UploadButton({ label, onUploaded }: Props) {
    const input = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    async function handleChange(file: File | undefined) {
        if (!file) {
            return;
        }

        setUploading(true);
        setError(null);

        try {
            onUploaded(await upload(file));
        } catch (failure) {
            setError(failure instanceof Error ? failure.message : 'Upload failed.');
        } finally {
            setUploading(false);
            if (input.current) {
                input.current.value = '';
            }
        }
    }

    return (
        <span className="inline-flex items-center gap-2">
            <input
                ref={input}
                type="file"
                accept="image/jpeg,image/png,image/gif,image/webp"
                className="hidden"
                onChange={(event) => handleChange(event.target.files?.[0])}
            />
            <button type="button" disabled={uploading} onClick={() => input.current?.click()} className={button}>
                {uploading ? 'Uploading…' : label}
            </button>
            {error && <span className="text-sm text-red-600">{error}</span>}
        </span>
    );
}
