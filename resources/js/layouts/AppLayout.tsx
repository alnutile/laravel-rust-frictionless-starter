import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { name, auth } = page.props;
    const { toast } = page.flash;

    return (
        <div className="min-h-screen bg-stone-50 text-stone-900">
            <header className="border-b border-stone-200 bg-white">
                <nav className="mx-auto flex max-w-3xl items-center justify-between px-6 py-4">
                    <Link href="/" className="font-serif text-2xl">
                        {name}
                    </Link>
                    <div className="flex items-center gap-4 text-sm">
                        {auth.user ? (
                            <>
                                <Link href="/dashboard/posts" className="hover:underline">
                                    My posts
                                </Link>
                                <Link href="/logout" method="post" as="button" className="hover:underline">
                                    Log out
                                </Link>
                            </>
                        ) : (
                            <Link href="/login" className="hover:underline">
                                Log in
                            </Link>
                        )}
                    </div>
                </nav>
            </header>
            <main className="mx-auto max-w-3xl px-6 py-10">
                {typeof toast === 'string' && (
                    <div role="status" className="mb-6 rounded-md bg-emerald-50 px-4 py-3 text-sm text-emerald-800">
                        {toast}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
