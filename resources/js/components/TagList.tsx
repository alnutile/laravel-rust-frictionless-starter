import { Link } from '@inertiajs/react';

import { Badge } from '@/components/ui/badge';

import type { Tag } from '../types';

export default function TagList({ tags }: { tags: Tag[] }) {
    if (tags.length === 0) {
        return null;
    }

    return (
        <ul className="flex flex-wrap gap-2" aria-label="Tags">
            {tags.map((tag) => (
                <li key={tag.id}>
                    <Badge variant="secondary" render={<Link href={`/tags/${tag.slug}`} />}>
                        {tag.name}
                    </Badge>
                </li>
            ))}
        </ul>
    );
}
