interface FactListProps {
  /** What each line is about and what to say of it; those with null are left out. */
  facts: [label: string, value: string | null][];
}

/** A few facts, one line each: the label at the left, the value at the right. */
const FactList = ({ facts }: FactListProps) => {

  return (
    <dl className="flex flex-col gap-0.5 tabular-nums">
      {facts.map(([label, value]) => value !== null && (
        <div key={label} className="flex items-baseline justify-between gap-3">
          <dt className="shrink-0 font-semibold">{label}</dt>
          <dd className="text-right">{value}</dd>
        </div>
      ))}
    </dl>
  );
};

export default FactList;
