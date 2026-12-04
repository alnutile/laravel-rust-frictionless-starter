export default function Paragraphs({ text }: { text: string | null }) {
    if (!text) {
        return null;
    }

    return (
        <div className="flex flex-col gap-4 leading-relaxed">
            {text.split(/\n\s*\n/).map((paragraph, index) => (
                <p key={index}>{paragraph}</p>
            ))}
        </div>
    );
}
