import { Head, Link } from '@inertiajs/react';

import TagList from '../../components/TagList';
import { Badge } from '@/components/ui/badge';
import { Card } from '@/components/ui/card';
import AppLayout from '../../layouts/AppLayout';
import type { Tag } from '../../types';

interface PostCard {
    title: string;
    slug: string;
    excerpt: string | null;
    cover_image: string | null;
    published_at: string | null;
    published_on: string | null;
    tags: Tag[];
}

interface Props {
    posts: PostCard[];
    tags: Tag[];
    filters: { tag: string | null };
}

const PLACEHOLDER = '/images/post-default.svg';

export default function Index({ posts, tags, filters }: Props) {
    return (
        <AppLayout>
            <Head title="Home" />
            <section className="py-12 md:py-16">
                <Badge>// AI &amp; No-Code</Badge>
                <h1 className="mt-6 mb-6 text-5xl leading-[1.05] font-bold tracking-[-0.03em] md:text-7xl">
                    Welcome to <span className="text-primary">DailyAi.</span>
                </h1>
                <p className="max-w-2xl text-xl text-muted-foreground md:text-2xl">
                    Blog posts about how you can start using AI today — practical workflows for the rest of us.
                </p>
            </section>

            <section className="mb-24">
                <div className="mb-8 flex items-baseline justify-between border-b-[3px] border-ink pb-4">
                    <h2 className="text-2xl font-bold tracking-tight uppercase md:text-3xl">
                        {filters.tag ? `Tagged ${filters.tag}` : 'Latest Entries'}
                    </h2>
                    {filters.tag && (
                        <Link
                            href="/"
                            className="font-sans text-sm font-semibold tracking-widest text-primary uppercase"
                        >
                            View all →
                        </Link>
                    )}
                </div>
                {!filters.tag && (
                    <div className="mb-10">
                        <TagList tags={tags} />
                    </div>
                )}
                {posts.length === 0 ? (
                    <p className="py-8 text-center text-muted-foreground">No posts found.</p>
                ) : (
                    <div role="feed" className="flex flex-col gap-8">
                        {posts.map((post) => (
                            <PostCardItem key={post.slug} post={post} />
                        ))}
                    </div>
                )}
            </section>
        </AppLayout>
    );
}

function PostCardItem({ post }: { post: PostCard }) {
    const href = `/posts/${post.slug}`;

    return (
        <Card
            role="article"
            className="gap-0 overflow-hidden py-0 transition-[transform,box-shadow] duration-75 ease-out hover:-translate-x-0.5 hover:-translate-y-0.5 hover:shadow-[8px_8px_0_0_var(--color-foreground)]"
        >
            <div className="flex flex-col sm:flex-row">
                <Link
                    href={href}
                    className="block aspect-square shrink-0 overflow-hidden border-ink bg-surface-container max-sm:border-b-[3px] sm:aspect-auto sm:w-[180px] sm:border-r-[3px]"
                    aria-label={`View ${post.title}`}
                >
                    <img
                        src={post.cover_image ?? PLACEHOLDER}
                        alt={post.cover_image ? `Preview image for ${post.title}` : 'DailyAi default cover'}
                        className="h-full w-full object-cover"
                        loading="lazy"
                        decoding="async"
                        width={180}
                        height={180}
                    />
                </Link>
                <div className="flex-1 p-6">
                    <div className="mb-3 flex flex-col gap-2 sm:flex-row sm:items-baseline sm:justify-between">
                        <h2 className="text-2xl leading-tight font-bold md:text-3xl">
                            <Link href={href} className="hover:text-primary hover:underline">
                                {post.title}
                            </Link>
                        </h2>
                        {post.published_on && post.published_at && (
                            <time
                                dateTime={post.published_at}
                                className="shrink-0 font-sans text-xs tracking-widest text-muted-foreground uppercase"
                            >
                                {post.published_on}
                            </time>
                        )}
                    </div>
                    {post.excerpt && <p className="mb-3 text-muted-foreground">{post.excerpt}</p>}
                    <Link href={href} className="font-sans text-sm font-semibold tracking-wider text-primary uppercase">
                        Read post →
                    </Link>
                </div>
            </div>
        </Card>
    );
}
