import { useEffect, useState } from "react";
import { getAgreement } from "@/services/sim-service";
import type { AgreementRequest, AgreementView } from "@/types";

export const useAgreement = (request: AgreementRequest | null): AgreementView | null => {

  const [loaded, setLoaded] = useState<{ request: AgreementRequest; view: AgreementView } | null>(null);

  useEffect(() => {
    if (!request) return;
    let live = true;
    getAgreement(request.resource, request.kind, request.from, request.to).then(
      (view) => {
        if (live && view) setLoaded({ request, view });
      },
      () => {},
    );
    return () => {
      live = false;
    };
  }, [request]);

  return loaded && loaded.request === request ? loaded.view : null;
};
