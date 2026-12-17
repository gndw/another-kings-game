import { useEffect, useState } from "react";

export interface LoadState<T> {
  data: T | null;
  error: string | null;
  refreshing: boolean;
}

const cache = new Map<() => Promise<unknown>, unknown>();

export const useLoad = <T,>(load: () => Promise<T>, refreshKey?: string): LoadState<T> => {
  const [state, setState] = useState<LoadState<T>>(() => ({
    data: (cache.get(load) as T | undefined) ?? null,
    error: null,
    refreshing: true,
  }));

  useEffect(() => {
    let live = true;
    load().then(
      (data) => {
        cache.set(load, data);
        if (live) setState({ data, error: null, refreshing: false });
      },
      (e) => {
        if (live) setState((s) => ({ data: s.data, error: s.data ? null : String(e), refreshing: false }));
      },
    );
    return () => {
      live = false;
    };
  }, [load, refreshKey]);

  return state;
};
