import CenterTemplate from "../templates/CenterTemplate/CenterTemplate";
import StatusMessage from "../components/level-1/StatusMessage/StatusMessage";

interface LoadStatusContainerProps {
  what: string;
  error: string | null;
}

const LoadStatusContainer = ({ what, error }: LoadStatusContainerProps) => {

  return (
    <CenterTemplate padding={32}>
      {error
        ? <StatusMessage error message={`Failed to load ${what}: ${error}`} />
        : <StatusMessage loading message={`Loading ${what}…`} />}
    </CenterTemplate>
  );
};

export default LoadStatusContainer;
