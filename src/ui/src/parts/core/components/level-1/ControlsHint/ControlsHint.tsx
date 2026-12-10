interface ControlsHintProps {
  hints: string[];
}

const ControlsHint = ({ hints }: ControlsHintProps) => {

  return <footer className="text-xs text-muted-foreground">{hints.join(" · ")}</footer>;
};

export default ControlsHint;
