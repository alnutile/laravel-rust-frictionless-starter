import { Form, Head, Link, router } from '@inertiajs/react';

import {
    AlertDialog,
    AlertDialogClose,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button, buttonVariants } from '@/components/ui/button';
import { cn } from '@/lib/utils';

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

const secondary = buttonVariants({ variant: 'outline' });

export default function Edit({ post, tags, uploads_enabled }: Props) {
    const isDraft = post.status === 'draft';
    const publication = `/dashboard/posts/${post.id}/publication`;

    return (
        <AppLayout>
            <Head title={`Edit ${post.title}`} />
            <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
                <h1 className="font-serif text-4xl">Edit post</h1>
                <div className="flex flex-wrap gap-3">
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
            {post.ai_tagged_at && <p className="mb-4 text-xs text-muted-foreground">Tags suggested by the AI.</p>}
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
                            <Button type="submit" disabled={processing}>
                                Save
                            </Button>
                            <AlertDialog>
                                <AlertDialogTrigger
                                    className={cn(buttonVariants({ variant: 'link' }), 'text-destructive')}
                                >
                                    Delete post
                                </AlertDialogTrigger>
                                <AlertDialogContent>
                                    <AlertDialogHeader>
                                        <AlertDialogTitle>Delete this post?</AlertDialogTitle>
                                        <AlertDialogDescription>
                                            &ldquo;{post.title}&rdquo; will be removed from the blog and your dashboard.
                                        </AlertDialogDescription>
                                    </AlertDialogHeader>
                                    <AlertDialogFooter>
                                        <AlertDialogClose className={secondary}>Cancel</AlertDialogClose>
                                        <AlertDialogClose
                                            value="confirm"
                                            className={buttonVariants({ variant: 'destructive' })}
                                            onClick={() => router.delete(`/dashboard/posts/${post.id}`)}
                                        >
                                            Delete post
                                        </AlertDialogClose>
                                    </AlertDialogFooter>
                                </AlertDialogContent>
                            </AlertDialog>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
