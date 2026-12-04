import { Link } from '@inertiajs/react';

import type { Tag } from '../types';

export default function TagList({ tags }: { tags: Tag[] }) {
    if (tags.length === 0) {
        return null;
    }

    return (
        <ul className="flex flex-wrap gap-2" aria-label="Tags">
            {tags.map((tag) => (
                <li key={tag.id}>
                    <Link href={`/tags/${tag.slug}`} className="tag">
                        {tag.name}
                    </Link>
                </li>
            ))}
        </ul>
    );
}
