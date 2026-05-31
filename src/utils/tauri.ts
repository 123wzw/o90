import { invoke } from '@tauri-apps/api/core';
import type {
  Container,
  ContainerStats,
  ContainerLogEntry,
  DockerStatus,
  NodeVersion,
  PythonVersion,
  VersionManagerInfo,
  SystemStats,
  ProcessInfo,
  DiskInfo,
  ExportResult,
  ImportResult
} from '@/types';

export async function checkDockerStatus(): Promise<DockerStatus> {
  return invoke<DockerStatus>('check_docker_status');
}

export async function listContainers(): Promise<Container[]> {
  return invoke<Container[]>('list_containers');
}

export async function startContainer(id: string): Promise<boolean> {
  return invoke<boolean>('start_container', { id });
}

export async function stopContainer(id: string): Promise<boolean> {
  return invoke<boolean>('stop_container', { id });
}

export async function restartContainer(id: string): Promise<boolean> {
  return invoke<boolean>('restart_container', { id });
}

export async function removeContainer(id: string): Promise<boolean> {
  return invoke<boolean>('remove_container', { id });
}

export async function getContainerLogs(id: string, tail?: number): Promise<ContainerLogEntry[]> {
  return invoke<ContainerLogEntry[]>('get_container_logs', { id, tail });
}

export async function getContainerStats(id: string): Promise<ContainerStats> {
  return invoke<ContainerStats>('get_container_stats', { id });
}

export async function checkNodeManager(): Promise<VersionManagerInfo> {
  return invoke<VersionManagerInfo>('check_node_manager');
}

export async function getCurrentNodeVersion(): Promise<string> {
  return invoke<string>('get_current_node_version');
}

export async function listNodeVersions(): Promise<NodeVersion[]> {
  return invoke<NodeVersion[]>('list_node_versions');
}

export async function switchNodeVersion(version: string): Promise<boolean> {
  return invoke<boolean>('switch_node_version', { version });
}

export async function installNodeVersion(version: string): Promise<boolean> {
  return invoke<boolean>('install_node_version', { version });
}

export async function checkPythonManager(): Promise<VersionManagerInfo> {
  return invoke<VersionManagerInfo>('check_python_manager');
}

export async function getCurrentPythonVersion(): Promise<string> {
  return invoke<string>('get_current_python_version');
}

export async function listPythonVersions(): Promise<PythonVersion[]> {
  return invoke<PythonVersion[]>('list_python_versions');
}

export async function switchPythonVersion(version: string): Promise<boolean> {
  return invoke<boolean>('switch_python_version', { version });
}

export async function installPythonVersion(version: string): Promise<boolean> {
  return invoke<boolean>('install_python_version', { version });
}

export async function getSystemStats(): Promise<SystemStats> {
  return invoke<SystemStats>('get_system_stats');
}

export async function getProcessList(): Promise<ProcessInfo[]> {
  return invoke<ProcessInfo[]>('get_process_list');
}

export async function getDiskInfo(): Promise<DiskInfo[]> {
  return invoke<DiskInfo[]>('get_disk_info');
}

export async function killProcess(pid: number): Promise<boolean> {
  return invoke<boolean>('kill_process', { pid });
}

export async function gracefulKillProcess(pid: number): Promise<boolean> {
  return invoke<boolean>('graceful_kill_process', { pid });
}

export async function getManagedContainerCount(): Promise<number> {
  return invoke<number>('get_managed_container_count');
}

export async function exportEnvironment(
  name: string,
  description?: string,
  includeContainers = true,
  includeNode = true,
  includePython = true,
  includeEnvVars = true
): Promise<ExportResult> {
  return invoke<ExportResult>('export_environment', {
    name,
    description,
    includeContainers,
    includeNode,
    includePython,
    includeEnvVars
  });
}

export async function importEnvironment(
  filePath: string,
  importContainers = true,
  importNode = true,
  importPython = true,
  importEnvVars = true,
  dryRun = false
): Promise<ImportResult> {
  return invoke<ImportResult>('import_environment', {
    filePath,
    importContainers,
    importNode,
    importPython,
    importEnvVars,
    dryRun
  });
}

export async function listExports(): Promise<ExportResult[]> {
  return invoke<ExportResult[]>('list_exports');
}

export async function deleteExport(filePath: string): Promise<boolean> {
  return invoke<boolean>('delete_export', { filePath });
}
