import { Head } from '@inertiajs/react';

import Paragraphs from '../../components/Paragraphs';
import TagList from '../../components/TagList';
import AppLayout from '../../layouts/AppLayout';
import type { Tag } from '../../types';

interface Props {
    post: {
        title: string;
        excerpt: string | null;
        body: string | null;
        published_at: string | null;
        author: string;
        tags: Tag[];
    };
    isDraft: boolean;
}

export default function Show({ post, isDraft }: Props) {
    return (
        <AppLayout>
            <Head title={post.title} />
            <article className="flex flex-col gap-6">
                {isDraft && (
                    <p className="rounded-md bg-amber-50 px-4 py-2 text-sm text-amber-800">
                        Draft preview — only you can see this.
                    </p>
                )}
                <header className="flex flex-col gap-2">
                    <h1 className="font-serif text-5xl">{post.title}</h1>
                    <p className="text-sm text-stone-500">
                        {post.author}
                        {post.published_at && ` · ${new Date(post.published_at).toLocaleDateString()}`}
                    </p>
                    <TagList tags={post.tags} />
                </header>
                {post.excerpt && <p className="text-lg text-stone-700">{post.excerpt}</p>}
                <Paragraphs text={post.body} />
            </article>
        </AppLayout>
    );
}
