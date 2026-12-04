import { useRef, useState } from 'react';

import UploadButton from './UploadButton';

interface Props {
    errors: Record<string, string>;
    post?: {
        title: string;
        excerpt: string | null;
        body: string | null;
        cover_image: string | null;
        ready_for_ai: boolean;
    };
    tags?: string;
    uploadsEnabled: boolean;
}

const input = 'rounded-md border border-stone-300 px-3 py-2';

export default function PostFields({ errors, post, tags, uploadsEnabled }: Props) {
    const body = useRef<HTMLTextAreaElement>(null);
    const [coverImage, setCoverImage] = useState(post?.cover_image ?? '');

    function insertImage(url: string) {
        const textarea = body.current;
        if (!textarea) {
            return;
        }

        const { selectionStart, selectionEnd, value } = textarea;
        const markdown = `\n![](${url})\n`;
        textarea.value = value.slice(0, selectionStart) + markdown + value.slice(selectionEnd);
        textarea.focus();
        textarea.selectionStart = textarea.selectionEnd = selectionStart + markdown.length;
    }

    return (
        <>
            {!uploadsEnabled && (
                <p className="border-2 border-ink bg-amber-50 px-4 py-2 text-sm text-amber-800">
                    Image uploads are off until a storage bucket is configured. You can still paste image URLs.
                </p>
            )}
            <label className="flex flex-col gap-1 text-sm">
                Title
                <input name="title" defaultValue={post?.title} className={input} />
                {errors.title && <span className="text-red-600">{errors.title}</span>}
            </label>
            <label className="flex flex-col gap-1 text-sm">
                Excerpt
                <textarea name="excerpt" rows={2} defaultValue={post?.excerpt ?? ''} className={input} />
                {errors.excerpt && <span className="text-red-600">{errors.excerpt}</span>}
            </label>
            <div className="flex flex-col gap-1 text-sm">
                <label htmlFor="cover_image">Cover image URL</label>
                <div className="flex flex-wrap items-center gap-2">
                    <input
                        id="cover_image"
                        name="cover_image"
                        value={coverImage}
                        onChange={(event) => setCoverImage(event.target.value)}
                        className={`${input} flex-1`}
                    />
                    {uploadsEnabled && <UploadButton label="Upload cover" onUploaded={setCoverImage} />}
                </div>
                {coverImage && <img src={coverImage} alt="Cover preview" className="mt-2 max-h-48 self-start" />}
                {errors.cover_image && <span className="text-red-600">{errors.cover_image}</span>}
            </div>
            <div className="flex flex-col gap-1 text-sm">
                <div className="flex items-center justify-between">
                    <label htmlFor="body">Body (markdown)</label>
                    {uploadsEnabled && <UploadButton label="Insert image" onUploaded={insertImage} />}
                </div>
                <textarea
                    id="body"
                    ref={body}
                    name="body"
                    rows={12}
                    defaultValue={post?.body ?? ''}
                    className={input}
                />
                {errors.body && <span className="text-red-600">{errors.body}</span>}
            </div>
            <label className="flex flex-col gap-1 text-sm">
                Tags (comma separated — leave empty and the AI will tag the post)
                <input name="tags" defaultValue={tags} className={input} />
                {errors.tags && <span className="text-red-600">{errors.tags}</span>}
            </label>
            <label className="flex items-center gap-2 text-sm">
                <input type="checkbox" name="ready_for_ai" value="1" defaultChecked={post?.ready_for_ai} />
                Ready for AI — the scheduled sweep expands this draft&apos;s body
            </label>
        </>
    );
}
