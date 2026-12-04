import { Form, Head } from '@inertiajs/react';

import AppLayout from '../../../layouts/AppLayout';
import PostFields from '../../../components/PostFields';

export default function Create({ uploads_enabled }: { uploads_enabled: boolean }) {
    return (
        <AppLayout>
            <Head title="New post" />
            <h1 className="mb-6 font-serif text-4xl">New post</h1>
            <Form action="/dashboard/posts" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <PostFields errors={errors} uploadsEnabled={uploads_enabled} />
                        <button
                            type="submit"
                            disabled={processing}
                            className="self-start rounded-md bg-stone-900 px-4 py-2 text-white disabled:opacity-50"
                        >
                            Save draft
                        </button>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
