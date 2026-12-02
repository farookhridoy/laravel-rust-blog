import { Form, Head, Link } from '@inertiajs/react';

import { Button, inputClass } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';
import type { Post, Summary, Taxonomy, User } from '../../types';

interface Props {
    posts: {
        data: {
            summary: Summary;
            post: Post & { user: User; category: Taxonomy; tags: Taxonomy[]; comments_count: number };
        }[];
        links: { url: string | null; label: string; active: boolean }[];
        total: number;
    };
    categories: (Taxonomy & { posts_count: number })[];
    tags: Taxonomy[];
    filters: { search: string | null; category: string | null; tag: string | null };
}

export default function Index({ posts, categories, tags, filters }: Props) {
    return (
        <BlogLayout>
            <Head title="Blog" />

            <Form action="/posts" method="get" className="flex flex-col gap-2 sm:flex-row">
                <input
                    name="search"
                    defaultValue={filters.search ?? ''}
                    placeholder="Search title, body or author"
                    className={inputClass}
                />
                <select name="category" defaultValue={filters.category ?? ''} className={inputClass}>
                    <option value="">All categories</option>
                    {categories.map((category) => (
                        <option key={category.id} value={category.slug}>
                            {category.name} ({category.posts_count})
                        </option>
                    ))}
                </select>
                <select name="tag" defaultValue={filters.tag ?? ''} className={inputClass}>
                    <option value="">All tags</option>
                    {tags.map((tag) => (
                        <option key={tag.id} value={tag.slug}>
                            {tag.name}
                        </option>
                    ))}
                </select>
                <Button>Search</Button>
            </Form>

            <p className="text-sm text-zinc-500">{posts.total} posts found</p>

            {posts.data.map(({ post, summary }) => (
                <article key={post.id} className="flex flex-col gap-2 rounded border border-zinc-200 bg-white p-5">
                    <Link href={`/posts/${post.slug}`} className="text-xl font-semibold">
                        {post.title}
                    </Link>
                    <p className="text-xs text-zinc-500">
                        {post.user.name} · {post.category.name} · {summary.reading_minutes} min read ·{' '}
                        {post.comments_count} comments
                    </p>
                    <p className="text-sm">{summary.excerpt}</p>
                    <p className="text-xs text-zinc-500">{post.tags.map((tag) => `#${tag.slug}`).join(' ')}</p>
                </article>
            ))}

            <nav className="flex flex-wrap gap-3 text-sm">
                {posts.links.map(
                    (link, index) =>
                        link.url && (
                            <Link
                                key={index}
                                href={link.url}
                                className={link.active ? 'font-bold' : ''}
                                dangerouslySetInnerHTML={{ __html: link.label }}
                            />
                        ),
                )}
            </nav>
        </BlogLayout>
    );
}
