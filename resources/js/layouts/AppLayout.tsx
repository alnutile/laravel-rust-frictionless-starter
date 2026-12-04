import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { auth } = page.props;
    const { toast } = page.flash;

    return (
        <div className="min-h-screen">
            <header className="mx-auto max-w-4xl border-b-[3px] border-ink px-6 py-8">
                <nav className="flex items-center justify-between">
                    <Link href="/" className="font-sans text-3xl font-bold tracking-tight">
                        DAILYAI
                    </Link>
                    <div className="flex items-center gap-6">
                        <Link href="/" className="nav-link">
                            Home
                        </Link>
                        <Link href="/about" className="nav-link">
                            About
                        </Link>
                        <Link href="/faq" className="nav-link">
                            FAQ
                        </Link>
                        {auth.user ? (
                            <>
                                <Link href="/dashboard/posts" className="nav-link">
                                    My posts
                                </Link>
                                <Link href="/settings/password" className="nav-link">
                                    Password
                                </Link>
                                <Link href="/logout" method="post" as="button" className="nav-link cursor-pointer">
                                    Log out
                                </Link>
                            </>
                        ) : (
                            <Link href="/login" className="nav-link">
                                Log in
                            </Link>
                        )}
                    </div>
                </nav>
            </header>
            <main className="mx-auto max-w-4xl px-6 py-10">
                {typeof toast === 'string' && (
                    <div
                        role="status"
                        className="mb-6 border-2 border-ink bg-emerald-50 px-4 py-3 text-sm text-emerald-800"
                    >
                        {toast}
                    </div>
                )}
                {children}
            </main>
            <footer className="mx-auto mt-12 max-w-4xl border-t border-stone-300 px-6 py-8 font-sans text-sm text-muted-foreground">
                DailyAi — Alfred Nutile
            </footer>
        </div>
    );
}
