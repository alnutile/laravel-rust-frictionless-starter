import { Head, Link } from '@inertiajs/react';

import TagList from '../../components/TagList';
import AppLayout from '../../layouts/AppLayout';
import type { Tag } from '../../types';

interface PostCard {
    title: string;
    slug: string;
    excerpt: string | null;
    published_at: string | null;
    author: string;
    tags: Tag[];
}

interface Props {
    posts: PostCard[];
    tags: Tag[];
    filters: { tag: string | null };
}

export default function Index({ posts, tags, filters }: Props) {
    return (
        <AppLayout>
            <Head title="Posts" />
            <div className="mb-8 flex flex-col gap-3">
                <h1 className="font-serif text-4xl">Latest posts</h1>
                {filters.tag && (
                    <p className="text-sm text-stone-600">
                        Tagged <strong>{filters.tag}</strong> ·{' '}
                        <Link href="/" className="underline">
                            clear
                        </Link>
                    </p>
                )}
                <TagList tags={tags} />
            </div>
            {posts.length === 0 ? (
                <p className="text-stone-600">No posts yet.</p>
            ) : (
                <ul className="flex flex-col gap-8">
                    {posts.map((post) => (
                        <li key={post.slug} className="flex flex-col gap-2">
                            <Link href={`/posts/${post.slug}`} className="font-serif text-2xl hover:underline">
                                {post.title}
                            </Link>
                            <p className="text-xs text-stone-500">
                                {post.author}
                                {post.published_at && ` · ${new Date(post.published_at).toLocaleDateString()}`}
                            </p>
                            {post.excerpt && <p className="text-stone-700">{post.excerpt}</p>}
                            <TagList tags={post.tags} />
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
