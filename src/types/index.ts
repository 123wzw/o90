export interface PortMapping {
  ip: string | null;
  private_port: number;
  public_port: number | null;
  protocol: string;
}

export interface Container {
  id: string;
  name: string;
  image: string;
  state: 'running' | 'stopped' | 'paused' | 'exited' | 'created' | 'restarting';
  ports: PortMapping[];
  created: number;
}

export interface ContainerStats {
  cpu_percent: number;
  memory_usage: number;
  memory_limit: number;
  network_rx: number;
  network_tx: number;
}

export interface ContainerLogEntry {
  timestamp: string;
  message: string;
}

export interface DockerStatus {
  is_installed: boolean;
  is_running: boolean;
  version: string | null;
}

export interface NodeVersion {
  version: string;
  is_default: boolean;
  is_current: boolean;
  path: string;
}

export interface PythonVersion {
  version: string;
  is_default: boolean;
  is_current: boolean;
  path: string;
}

export interface VersionManagerInfo {
  name: string;
  version: string;
  is_installed: boolean;
  path: string;
}

export interface SystemStats {
  cpu_usage: number;
  memory_total: number;
  memory_used: number;
  memory_free: number;
  disk_total: number;
  disk_used: number;
  disk_free: number;
  load_average: [number, number, number];
}

export interface ProcessInfo {
  pid: number;
  name: string;
  cpu_usage: number;
  memory_usage: number;
}

export interface DiskInfo {
  name: string;
  mount_point: string;
  total_space: number;
  used_space: number;
  free_space: number;
}

export interface Route {
  path: string;
  name: string;
  icon: string;
}

export interface EnvVar {
  key: string;
  value: string;
}

export interface PortMappingConfig {
  host_port: number;
  container_port: number;
  protocol: string;
  host_ip?: string;
}

export interface VolumeConfig {
  host_path: string;
  container_path: string;
  read_only: boolean;
}

export interface ContainerConfig {
  name: string;
  image: string;
  ports: PortMappingConfig[];
  env_vars: EnvVar[];
  volumes: VolumeConfig[];
  command?: string[];
  entrypoint?: string[];
  restart_policy: string;
  network_mode?: string;
}

export interface NpmPackage {
  name: string;
  version: string;
}

export interface PipPackage {
  name: string;
  version: string;
}

export interface NodeEnvironment {
  version: string;
  manager: string;
  global_packages: NpmPackage[];
}

export interface PythonEnvironment {
  version: string;
  manager: string;
  packages: PipPackage[];
}

export interface EnvironmentConfig {
  version: string;
  name: string;
  description?: string;
  created_at: number;
  containers: ContainerConfig[];
  node?: NodeEnvironment;
  python?: PythonEnvironment;
  env_vars: EnvVar[];
}

export interface ExportResult {
  path: string;
  filename: string;
  size: number;
}

export interface ImportResult {
  success: boolean;
  message: string;
  containers_imported: number;
  packages_installed: number;
  errors: string[];
}
