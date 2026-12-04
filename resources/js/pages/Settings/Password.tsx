import { Form, Head } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

const input = 'rounded-md border border-stone-300 px-3 py-2';

export default function Password() {
    return (
        <AppLayout>
            <Head title="Change password" />
            <div className="mx-auto flex max-w-sm flex-col gap-6">
                <h1 className="font-serif text-4xl">Change password</h1>
                <Form
                    action="/settings/password"
                    method="put"
                    resetOnSuccess
                    resetOnError
                    className="flex flex-col gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1 text-sm">
                                Current password
                                <input
                                    type="password"
                                    name="current_password"
                                    autoComplete="current-password"
                                    required
                                    className={input}
                                />
                                {errors.current_password && (
                                    <span className="text-red-600">{errors.current_password}</span>
                                )}
                            </label>
                            <label className="flex flex-col gap-1 text-sm">
                                New password
                                <input
                                    type="password"
                                    name="password"
                                    autoComplete="new-password"
                                    required
                                    className={input}
                                />
                                {errors.password && <span className="text-red-600">{errors.password}</span>}
                            </label>
                            <label className="flex flex-col gap-1 text-sm">
                                Confirm new password
                                <input
                                    type="password"
                                    name="password_confirmation"
                                    autoComplete="new-password"
                                    required
                                    className={input}
                                />
                            </label>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md bg-stone-900 px-4 py-2 text-white disabled:opacity-50"
                            >
                                Update password
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
