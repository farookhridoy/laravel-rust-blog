export interface User {
    id: number;
    name: string;
}

export interface Taxonomy {
    id: number;
    name: string;
    slug: string;
}

export interface Post {
    id: number;
    title: string;
    slug: string;
    body: string;
    status: 'draft' | 'published';
    category_id: number;
    created_at: string;
}

export interface Summary {
    excerpt: string;
    word_count: number;
    reading_minutes: number;
}
