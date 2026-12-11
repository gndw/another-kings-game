import { useEffect, useState } from "react";

export interface LoadState<T> {
  /** The latest data: the cached copy at first, then the fresh one once the refetch lands. */
  data: T | null;
  /** Set only when the fetch failed and there is no cached copy to fall back on. */
  error: string | null;
  /** A fetch is in flight (also true while showing cached data). */
  refreshing: boolean;
}

/**
 * The last result of each `services/` call, kept for the whole session (not persisted).
 * Keyed by the service function itself, so each call gets its own slot.
 */
const cache = new Map<() => Promise<unknown>, unknown>();

/**
 * Stale-while-revalidate: on mount, show the cached result of `load` straight away (if any),
 * and always refetch; when the refetch lands, the UI switches to the new data.
 * `load` must be a stable, module-level service function (e.g. `getLands`). When `refreshKey` changes
 * (e.g. the month, from `useMonth`), it fetches again, for data that changes as the game runs.
 */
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
        // Keep showing the cached copy if there is one; only surface the error otherwise.
        if (live) setState((s) => ({ data: s.data, error: s.data ? null : String(e), refreshing: false }));
      },
    );
    return () => {
      live = false;
    };
  }, [load, refreshKey]);

  return state;
};
