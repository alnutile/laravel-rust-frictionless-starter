import { Form, Head, Link } from '@inertiajs/react';

import AppLayout from '../../../layouts/AppLayout';
import PostFields from '../../../components/PostFields';

interface Props {
    post: {
        id: number;
        title: string;
        slug: string;
        excerpt: string | null;
        body: string | null;
        cover_image: string | null;
        status: 'draft' | 'published';
        ready_for_ai: boolean;
        ai_tagged_at: string | null;
    };
    tags: string;
    uploads_enabled: boolean;
}

const secondary = 'rounded-md border border-stone-300 bg-white px-4 py-2 text-sm hover:bg-stone-100';

export default function Edit({ post, tags, uploads_enabled }: Props) {
    const isDraft = post.status === 'draft';
    const publication = `/dashboard/posts/${post.id}/publication`;

    return (
        <AppLayout>
            <Head title={`Edit ${post.title}`} />
            <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
                <h1 className="font-serif text-4xl">Edit post</h1>
                <div className="flex flex-wrap gap-2">
                    <Link href={`/posts/${post.slug}`} className={secondary}>
                        {isDraft ? 'Preview' : 'View'}
                    </Link>
                    {isDraft && (
                        <Link
                            href={`/dashboard/posts/${post.id}/expansion`}
                            method="post"
                            as="button"
                            className={secondary}
                        >
                            Expand with AI
                        </Link>
                    )}
                    <Link href={publication} method={isDraft ? 'post' : 'delete'} as="button" className={secondary}>
                        {isDraft ? 'Publish' : 'Unpublish'}
                    </Link>
                </div>
            </div>
            {post.ai_tagged_at && <p className="mb-4 text-xs text-stone-500">Tags suggested by the AI.</p>}
            <Form
                key={post.body ?? ''}
                action={`/dashboard/posts/${post.id}`}
                method="put"
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <PostFields errors={errors} post={post} tags={tags} uploadsEnabled={uploads_enabled} />
                        <div className="flex items-center justify-between">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-stone-900 px-4 py-2 text-white disabled:opacity-50"
                            >
                                Save
                            </button>
                            <Link
                                href={`/dashboard/posts/${post.id}`}
                                method="delete"
                                as="button"
                                className="text-sm text-red-700 hover:underline"
                            >
                                Delete post
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
