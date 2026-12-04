import { Head, Link } from '@inertiajs/react';

import AppLayout from '../../../layouts/AppLayout';
import type { Tag } from '../../../types';

interface Props {
    posts: {
        id: number;
        title: string;
        slug: string;
        status: 'draft' | 'published';
        ready_for_ai: boolean;
        updated_at: string;
        tags: Tag[];
    }[];
}

export default function Index({ posts }: Props) {
    return (
        <AppLayout>
            <Head title="My posts" />
            <div className="mb-8 flex items-center justify-between">
                <h1 className="font-serif text-4xl">My posts</h1>
                <Link href="/dashboard/posts/create" className="rounded-md bg-stone-900 px-4 py-2 text-sm text-white">
                    New post
                </Link>
            </div>
            {posts.length === 0 ? (
                <p className="text-stone-600">You haven&apos;t written anything yet.</p>
            ) : (
                <ul className="divide-y divide-stone-200 rounded-md border border-stone-200 bg-white">
                    {posts.map((post) => (
                        <li key={post.id} className="flex items-center justify-between gap-4 px-4 py-3">
                            <div className="flex flex-col gap-1">
                                <Link href={`/dashboard/posts/${post.id}/edit`} className="font-medium hover:underline">
                                    {post.title}
                                </Link>
                                <span className="text-xs text-stone-500">
                                    {post.tags.map((tag) => tag.name).join(', ') || 'untagged'}
                                    {post.ready_for_ai && ' · queued for AI'}
                                </span>
                            </div>
                            <span
                                className={`rounded-full px-2 py-0.5 text-xs ${post.status === 'published' ? 'bg-emerald-100 text-emerald-800' : 'bg-amber-100 text-amber-800'}`}
                            >
                                {post.status}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
