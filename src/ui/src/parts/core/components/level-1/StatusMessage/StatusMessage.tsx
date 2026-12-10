import { cn } from "cn";
import { Spinner } from "@/parts/core/components/ui/spinner";

interface StatusMessageProps {
  message: string;
  loading?: boolean;
  error?: boolean;
}

const StatusMessage = ({ message, loading = false, error = false }: StatusMessageProps) => {

  return (
    <div className={cn("flex items-center gap-3 font-heading", error ? "text-destructive" : "text-foreground")}>
      {loading && <Spinner className="size-5" />}
      {message}
    </div>
  );
};

export default StatusMessage;
