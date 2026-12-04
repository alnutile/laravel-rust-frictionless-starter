import { Head, Link } from '@inertiajs/react';

import { Badge } from '@/components/ui/badge';
import { buttonVariants } from '@/components/ui/button';
import { Card } from '@/components/ui/card';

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
                <Link href="/dashboard/posts/create" className={buttonVariants()}>
                    New post
                </Link>
            </div>
            {posts.length === 0 ? (
                <p className="text-muted-foreground">You haven&apos;t written anything yet.</p>
            ) : (
                <Card className="gap-0 py-0">
                    <ul className="divide-y-2 divide-ink">
                        {posts.map((post) => (
                            <li key={post.id} className="flex items-center justify-between gap-4 px-4 py-3">
                                <div className="flex flex-col gap-1">
                                    <Link
                                        href={`/dashboard/posts/${post.id}/edit`}
                                        className="font-sans font-semibold hover:text-primary hover:underline"
                                    >
                                        {post.title}
                                    </Link>
                                    <span className="text-xs text-muted-foreground">
                                        {post.tags.map((tag) => tag.name).join(', ') || 'untagged'}
                                        {post.ready_for_ai && ' · queued for AI'}
                                    </span>
                                </div>
                                <Badge variant={post.status === 'published' ? 'default' : 'outline'}>
                                    {post.status}
                                </Badge>
                            </li>
                        ))}
                    </ul>
                </Card>
            )}
        </AppLayout>
    );
}
