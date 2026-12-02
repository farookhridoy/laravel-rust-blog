import { Form, Head, Link, router } from '@inertiajs/react';

import { Button, inputClass } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';
import type { Post, Summary, Taxonomy, User } from '../../types';

interface Props {
    post: Post & {
        user: User;
        category: Taxonomy;
        tags: Taxonomy[];
        comments: { id: number; body: string; user: User }[];
    };
    summary: Summary;
    canManage: boolean;
    auth: { user: User | null };
}

export default function Show({ post, summary, canManage, auth }: Props) {
    const destroy = () => {
        if (window.confirm('Delete this post?')) {
            router.delete(`/posts/${post.slug}`);
        }
    };

    return (
        <BlogLayout>
            <Head title={post.title} />

            <article className="flex flex-col gap-3 rounded border border-zinc-200 bg-white p-5">
                <h1 className="text-2xl font-semibold">{post.title}</h1>
                <p className="text-xs text-zinc-500">
                    {post.user.name} · {post.category.name} · {summary.word_count} words · {summary.reading_minutes} min
                    read{post.status === 'draft' && ' · Draft'}
                </p>
                <p className="whitespace-pre-line">{post.body}</p>
                <p className="text-xs text-zinc-500">{post.tags.map((tag) => `#${tag.slug}`).join(' ')}</p>

                {canManage && (
                    <div className="flex gap-4 text-sm">
                        <Link href={`/posts/${post.slug}/edit`}>Edit</Link>
                        <button type="button" onClick={destroy} className="cursor-pointer text-red-600">
                            Delete
                        </button>
                    </div>
                )}
            </article>

            <section className="flex flex-col gap-3">
                <h2 className="font-semibold">Comments ({post.comments.length})</h2>

                {auth.user && post.status === 'published' && (
                    <Form
                        action={`/posts/${post.slug}/comments`}
                        method="post"
                        resetOnSuccess
                        className="flex flex-col gap-2"
                    >
                        {({ errors, processing }) => (
                            <>
                                <textarea name="body" rows={3} aria-label="Comment" className={inputClass} />
                                {errors.body && <p className="text-sm text-red-600">{errors.body}</p>}
                                <Button disabled={processing}>Add comment</Button>
                            </>
                        )}
                    </Form>
                )}

                {post.comments.map((comment) => (
                    <div key={comment.id} className="rounded border border-zinc-200 bg-white p-3 text-sm">
                        <p className="font-medium">{comment.user.name}</p>
                        <p>{comment.body}</p>
                    </div>
                ))}
            </section>
        </BlogLayout>
    );
}
