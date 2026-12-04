export interface User {
    id: number;
    name: string;
    email: string;
}

export interface Tag {
    id: number;
    name: string;
    slug: string;
}

export interface SharedProps {
    name: string;
    auth: { user: User | null };
    [key: string]: unknown;
}
