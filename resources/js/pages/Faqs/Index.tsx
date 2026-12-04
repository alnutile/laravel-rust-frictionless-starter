import { Head, Link } from '@inertiajs/react';

import { Badge } from '@/components/ui/badge';

import AppLayout from '../../layouts/AppLayout';

interface Faq {
    question: string;
    answer: string;
}

interface Props {
    groups: { title: string; slug: string; faq: Faq[] }[];
}

export default function Index({ groups }: Props) {
    const faqs = groups.flatMap((group) => group.faq);
    const schema = {
        '@context': 'https://schema.org',
        '@type': 'FAQPage',
        mainEntity: faqs.map((faq) => ({
            '@type': 'Question',
            name: faq.question,
            acceptedAnswer: { '@type': 'Answer', text: faq.answer },
        })),
    };

    return (
        <AppLayout>
            <Head title="FAQ">
                <meta
                    name="description"
                    content="Answers to common questions about AI, no-code, and automation — pulled from the guides on the DailyAi blog."
                />
            </Head>
            <div className="mx-auto max-w-3xl">
                <header className="mb-12">
                    <Badge>// FAQ</Badge>
                    <h1 className="mt-4 mb-4 text-5xl">Frequently asked questions</h1>
                    <p className="text-xl text-muted-foreground">
                        {faqs.length} straight answers about AI, no-code, and automation — for the rest of us. Each one
                        is pulled from a full guide on the blog, linked below.
                    </p>
                </header>

                {groups.map((group) => (
                    <section key={group.slug} className="mb-12 border-b-[3px] border-ink pb-8">
                        <h2 className="mb-6 text-2xl font-bold">
                            <Link href={`/posts/${group.slug}`} className="hover:text-primary hover:underline">
                                {group.title}
                            </Link>
                        </h2>
                        <dl>
                            {group.faq.map((faq) => (
                                <div key={faq.question} className="brutal-card mb-4 p-4">
                                    <dt className="mb-2 font-sans text-lg font-bold">{faq.question}</dt>
                                    <dd className="leading-relaxed">{faq.answer}</dd>
                                </div>
                            ))}
                        </dl>
                        <Link
                            href={`/posts/${group.slug}`}
                            className="font-sans text-sm font-semibold tracking-wider text-primary uppercase"
                        >
                            Read the full post →
                        </Link>
                    </section>
                ))}

                <script
                    type="application/ld+json"
                    dangerouslySetInnerHTML={{ __html: JSON.stringify(schema).replace(/</g, '\\u003c') }}
                />
            </div>
        </AppLayout>
    );
}
