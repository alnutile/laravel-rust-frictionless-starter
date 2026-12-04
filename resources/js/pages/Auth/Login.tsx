import { Form, Head } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

export default function Login() {
    return (
        <AppLayout>
            <Head title="Log in" />
            <div className="mx-auto flex max-w-sm flex-col gap-6">
                <h1 className="font-serif text-4xl">Log in</h1>
                <Form action="/login" method="post" className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1 text-sm">
                                Email
                                <input
                                    type="email"
                                    name="email"
                                    required
                                    className="rounded-md border border-stone-300 px-3 py-2"
                                />
                                {errors.email && <span className="text-red-600">{errors.email}</span>}
                            </label>
                            <label className="flex flex-col gap-1 text-sm">
                                Password
                                <input
                                    type="password"
                                    name="password"
                                    required
                                    className="rounded-md border border-stone-300 px-3 py-2"
                                />
                                {errors.password && <span className="text-red-600">{errors.password}</span>}
                            </label>
                            <label className="flex items-center gap-2 text-sm">
                                <input type="checkbox" name="remember" value="1" />
                                Remember me
                            </label>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-stone-900 px-4 py-2 text-white disabled:opacity-50"
                            >
                                Log in
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
