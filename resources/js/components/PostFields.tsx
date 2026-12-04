import { useRef, useState } from 'react';

import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';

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
            <div className="flex flex-col gap-2">
                <Label htmlFor="title">Title</Label>
                <Input
                    id="title"
                    name="title"
                    defaultValue={post?.title}
                    aria-invalid={errors.title ? true : undefined}
                />
                {errors.title && <span className="text-sm text-destructive">{errors.title}</span>}
            </div>
            <div className="flex flex-col gap-2">
                <Label htmlFor="excerpt">Excerpt</Label>
                <Textarea
                    id="excerpt"
                    name="excerpt"
                    rows={2}
                    defaultValue={post?.excerpt ?? ''}
                    aria-invalid={errors.excerpt ? true : undefined}
                />
                {errors.excerpt && <span className="text-sm text-destructive">{errors.excerpt}</span>}
            </div>
            <div className="flex flex-col gap-2">
                <Label htmlFor="cover_image">Cover image URL</Label>
                <div className="flex flex-wrap items-center gap-2">
                    <Input
                        id="cover_image"
                        name="cover_image"
                        value={coverImage}
                        onValueChange={setCoverImage}
                        className="flex-1"
                        aria-invalid={errors.cover_image ? true : undefined}
                    />
                    {uploadsEnabled && <UploadButton label="Upload cover" onUploaded={setCoverImage} />}
                </div>
                {coverImage && (
                    <img
                        src={coverImage}
                        alt="Cover preview"
                        className="mt-2 max-h-48 self-start border-2 border-ink"
                    />
                )}
                {errors.cover_image && <span className="text-sm text-destructive">{errors.cover_image}</span>}
            </div>
            <div className="flex flex-col gap-2">
                <div className="flex items-center justify-between">
                    <Label htmlFor="body">Body (markdown)</Label>
                    {uploadsEnabled && <UploadButton label="Insert image" onUploaded={insertImage} />}
                </div>
                <Textarea
                    id="body"
                    ref={body}
                    name="body"
                    rows={12}
                    defaultValue={post?.body ?? ''}
                    className="field-sizing-fixed font-mono"
                    aria-invalid={errors.body ? true : undefined}
                />
                {errors.body && <span className="text-sm text-destructive">{errors.body}</span>}
            </div>
            <div className="flex flex-col gap-2">
                <Label htmlFor="tags">Tags (comma separated — leave empty and the AI will tag the post)</Label>
                <Input id="tags" name="tags" defaultValue={tags} aria-invalid={errors.tags ? true : undefined} />
                {errors.tags && <span className="text-sm text-destructive">{errors.tags}</span>}
            </div>
            <div className="flex items-center gap-2">
                <Checkbox id="ready_for_ai" name="ready_for_ai" value="1" defaultChecked={post?.ready_for_ai} />
                <Label htmlFor="ready_for_ai">Ready for AI — the scheduled sweep expands this draft&apos;s body</Label>
            </div>
        </>
    );
}
