import { Link } from '@inertiajs/react';

import type { Tag } from '../types';

export default function TagList({ tags }: { tags: Tag[] }) {
    if (tags.length === 0) {
        return null;
    }

    return (
        <ul className="flex flex-wrap gap-2">
            {tags.map((tag) => (
                <li key={tag.id}>
                    <Link
                        href={`/?tag=${tag.slug}`}
                        className="rounded-full bg-stone-200 px-3 py-1 text-xs text-stone-700 hover:bg-stone-300"
                    >
                        {tag.name}
                    </Link>
                </li>
            ))}
        </ul>
    );
}
