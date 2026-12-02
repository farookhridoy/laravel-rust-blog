import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { User } from '../types';

export default function BlogLayout({ children }: { children: ReactNode }) {
    const { auth, status } = usePage<{ auth: { user: User | null }; status: string | null }>().props;

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-800">
            <header className="border-b border-zinc-200 bg-white">
                <nav className="mx-auto flex max-w-3xl flex-wrap items-center gap-4 px-4 py-4 text-sm">
                    <Link href="/posts" className="mr-auto text-lg font-semibold">
                        Simple Blog
                    </Link>
                    <Link href="/authors">Authors</Link>
                    {auth.user ? (
                        <>
                            <Link href="/posts/create">New post</Link>
                            <Link href="/logout" method="post" as="button" className="cursor-pointer">
                                Log out ({auth.user.name})
                            </Link>
                        </>
                    ) : (
                        <>
                            <Link href="/login">Log in</Link>
                            <Link href="/register">Register</Link>
                        </>
                    )}
                </nav>
            </header>
            <main className="mx-auto flex max-w-3xl flex-col gap-6 px-4 py-8">
                {status && <p className="rounded bg-green-100 px-4 py-2 text-sm text-green-800">{status}</p>}
                {children}
            </main>
        </div>
    );
}
