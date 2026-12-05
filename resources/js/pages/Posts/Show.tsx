import { Head } from '@inertiajs/react';

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';

import TagList from '../../components/TagList';
import AppLayout from '../../layouts/AppLayout';
import type { Tag } from '../../types';

interface Props {
    post: {
        title: string;
        excerpt: string | null;
        body_html: string;
        cover_image: string | null;
        published_at: string | null;
        published_on: string | null;
        author: string;
        tags: Tag[];
        latest_update: {
            body_html: string;
            generated_at: string;
            generated_on: string;
        } | null;
    };
    isDraft: boolean;
}

export default function Show({ post, isDraft }: Props) {
    return (
        <AppLayout>
            <Head title={post.title}>{post.excerpt && <meta name="description" content={post.excerpt} />}</Head>
            <article>
                {post.latest_update && (
                    <Card
                        role="region"
                        aria-labelledby="post-updates-title"
                        className="mx-auto mb-10 max-w-3xl gap-4"
                        data-testid="post-updates"
                    >
                        <CardHeader>
                            <CardTitle id="post-updates-title" className="text-lg uppercase tracking-wide">
                                Updates —{' '}
                                <time dateTime={post.latest_update.generated_at}>
                                    {post.latest_update.generated_on}
                                </time>
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            <div
                                className="post-body text-base"
                                dangerouslySetInnerHTML={{ __html: post.latest_update.body_html }}
                            />
                        </CardContent>
                    </Card>
                )}
                <header className="mx-auto mb-10 max-w-3xl">
                    {isDraft && (
                        <p className="mb-6 border-2 border-ink bg-amber-50 px-4 py-2 font-sans text-sm text-amber-800">
                            Draft preview — only you can see this.
                        </p>
                    )}
                    {post.published_on && post.published_at && (
                        <div className="mb-2 font-sans text-sm text-muted-foreground">
                            <time dateTime={post.published_at}>{post.published_on}</time>
                        </div>
                    )}
                    <h1 className="mb-6 text-5xl">{post.title}</h1>
                    {post.excerpt && <p className="text-xl text-muted-foreground">{post.excerpt}</p>}
                    <div className="mt-4">
                        <TagList tags={post.tags} />
                    </div>
                </header>

                {post.cover_image && (
                    <div className="feature-image mx-auto mt-2 mb-10 max-w-4xl">
                        <img
                            src={post.cover_image}
                            alt={`Featured image for "${post.title}"`}
                            loading="eager"
                            decoding="async"
                            width={1200}
                            height={675}
                        />
                    </div>
                )}

                <div className="post-body mx-auto max-w-3xl" dangerouslySetInnerHTML={{ __html: post.body_html }} />
            </article>
        </AppLayout>
    );
}
