import { writable, derived } from 'svelte/store';
import type {
  Container,
  DockerStatus,
  NodeVersion,
  PythonVersion,
  SystemStats,
  VersionManagerInfo
} from '@/types';

export const isLoading = writable<boolean>(false);
export const error = writable<string | null>(null);
export const currentRoute = writable<string>('/');

export const dockerStatus = writable<DockerStatus | null>(null);
export const containers = writable<Container[]>([]);
export const selectedContainer = writable<Container | null>(null);

export const nodeManager = writable<VersionManagerInfo | null>(null);
export const nodeVersions = writable<NodeVersion[]>([]);
export const currentNodeVersion = writable<string>('');

export const pythonManager = writable<VersionManagerInfo | null>(null);
export const pythonVersions = writable<PythonVersion[]>([]);
export const currentPythonVersion = writable<string>('');

export const systemStats = writable<SystemStats | null>(null);
export const statsHistory = writable<SystemStats[]>([]);

export const runningContainersCount = derived(containers, $containers =>
  $containers.filter(c => c.state === 'running').length
);

export const stoppedContainersCount = derived(containers, $containers =>
  $containers.filter(c => c.state !== 'running').length
);

export function setError(message: string) {
  error.set(message);
  setTimeout(() => error.set(null), 5000);
}

export function addStatsHistory(stats: SystemStats) {
  statsHistory.update(history => {
    const newHistory = [...history, stats];
    if (newHistory.length > 60) {
      newHistory.shift();
    }
    return newHistory;
  });
}

export async function withLoading<T>(fn: () => Promise<T>): Promise<T | null> {
  isLoading.set(true);
  try {
    const result = await fn();
    return result;
  } catch (e) {
    setError(e instanceof Error ? e.message : String(e));
    return null;
  } finally {
    isLoading.set(false);
  }
}
