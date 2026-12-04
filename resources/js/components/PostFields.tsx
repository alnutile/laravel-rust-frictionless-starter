interface Props {
    errors: Record<string, string>;
    post?: {
        title: string;
        excerpt: string | null;
        body: string | null;
        ready_for_ai: boolean;
    };
    tags?: string;
}

const input = 'rounded-md border border-stone-300 px-3 py-2';

export default function PostFields({ errors, post, tags }: Props) {
    return (
        <>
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
            <label className="flex flex-col gap-1 text-sm">
                Body
                <textarea name="body" rows={12} defaultValue={post?.body ?? ''} className={input} />
                {errors.body && <span className="text-red-600">{errors.body}</span>}
            </label>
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
