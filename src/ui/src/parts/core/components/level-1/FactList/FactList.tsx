interface FactListProps {
  facts: [label: string, value: string | null][];
}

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
