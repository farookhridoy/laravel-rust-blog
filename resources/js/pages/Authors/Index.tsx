import { Head } from '@inertiajs/react';

import BlogLayout from '../../layouts/BlogLayout';

export default function Index({ authors }: { authors: { id: number; name: string; posts: number }[] }) {
    return (
        <BlogLayout>
            <Head title="Top authors" />
            <h1 className="text-2xl font-semibold">Top authors</h1>
            <ol className="flex flex-col gap-2">
                {authors.map((author) => (
                    <li key={author.id} className="flex justify-between rounded border border-zinc-200 bg-white p-3">
                        <span>{author.name}</span>
                        <span className="text-zinc-500">{author.posts} posts</span>
                    </li>
                ))}
            </ol>
        </BlogLayout>
    );
}
