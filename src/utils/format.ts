export function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
}

export function formatPercent(value: number): string {
  return value.toFixed(1) + '%';
}

export function formatUptime(timestamp: number): string {
  const now = Date.now() / 1000;
  const diff = Math.floor(now - timestamp);
  
  if (diff < 60) return `${diff} seconds ago`;
  if (diff < 3600) return `${Math.floor(diff / 60)} minutes ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} hours ago`;
  return `${Math.floor(diff / 86400)} days ago`;
}

export function formatDate(timestamp: number): string {
  return new Date(timestamp * 1000).toLocaleString();
}

export function getStateColor(state: string): string {
  const colors: Record<string, string> = {
    running: 'text-success-500 bg-success-500/10',
    stopped: 'text-dark-400 bg-dark-400/10',
    paused: 'text-warning-500 bg-warning-500/10',
    exited: 'text-danger-500 bg-danger-500/10',
    created: 'text-primary-500 bg-primary-500/10',
    restarting: 'text-warning-500 bg-warning-500/10'
  };
  return colors[state] || colors.stopped;
}

export function getStateLabel(state: string): string {
  return state.charAt(0).toUpperCase() + state.slice(1);
}

export function truncateId(id: string, length = 12): string {
  return id.slice(0, length);
}
