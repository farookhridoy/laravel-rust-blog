import { Form, Head } from '@inertiajs/react';

import { Button, Field, Input, inputClass } from '../../components/form';
import BlogLayout from '../../layouts/BlogLayout';
import type { Post, Taxonomy } from '../../types';

interface Props {
    post: (Post & { tags: Taxonomy[] }) | null;
    categories: Taxonomy[];
    tags: Taxonomy[];
}

export default function PostForm({ post, categories, tags }: Props) {
    const title = post ? 'Edit post' : 'New post';
    const selected = new Set(post?.tags.map((tag) => tag.id));

    return (
        <BlogLayout>
            <Head title={title} />
            <h1 className="text-2xl font-semibold">{title}</h1>

            <Form
                action={post ? `/posts/${post.slug}` : '/posts'}
                method={post ? 'put' : 'post'}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Input label="Title" name="title" defaultValue={post?.title} error={errors.title} />
                        <Field label="Body" error={errors.body}>
                            <textarea name="body" rows={10} defaultValue={post?.body} className={inputClass} />
                        </Field>
                        <Field label="Category" error={errors.category_id}>
                            <select name="category_id" defaultValue={post?.category_id} className={inputClass}>
                                {categories.map((category) => (
                                    <option key={category.id} value={category.id}>
                                        {category.name}
                                    </option>
                                ))}
                            </select>
                        </Field>
                        <Field label="Status" error={errors.status}>
                            <select name="status" defaultValue={post?.status ?? 'published'} className={inputClass}>
                                <option value="published">Published</option>
                                <option value="draft">Draft</option>
                            </select>
                        </Field>
                        <fieldset className="flex flex-wrap gap-3 text-sm">
                            <legend className="mb-1 font-medium">Tags</legend>
                            {tags.map((tag) => (
                                <label key={tag.id} className="flex items-center gap-1">
                                    <input
                                        type="checkbox"
                                        name="tag_ids[]"
                                        value={tag.id}
                                        defaultChecked={selected.has(tag.id)}
                                    />
                                    {tag.name}
                                </label>
                            ))}
                        </fieldset>
                        <Button disabled={processing}>Save</Button>
                    </>
                )}
            </Form>
        </BlogLayout>
    );
}
