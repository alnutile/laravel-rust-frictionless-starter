import { useRef, useState } from 'react';

import { Button } from '@/components/ui/button';

interface Props {
    label: string;
    onUploaded: (url: string) => void;
}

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
            <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={uploading}
                onClick={() => input.current?.click()}
            >
                {uploading ? 'Uploading…' : label}
            </Button>
            {error && <span className="text-sm text-destructive">{error}</span>}
        </span>
    );
}
