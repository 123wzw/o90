<script lang="ts">
  import { onMount } from 'svelte';
  import { Download, Upload, Package, Trash2, Play, Settings, Box, Code2, Settings2 } from 'lucide-svelte';
  import { exportEnvironment, importEnvironment, listExports, deleteExport } from '@/utils/tauri';
  import type { ExportResult, ImportResult } from '@/types';

  let exportList: ExportResult[] = [];
  let exportName = '';
  let exportDescription = '';
  let includeContainers = true;
  let includeNode = true;
  let includePython = true;
  let includeEnvVars = true;
  let importFilePath = '';
  let importContainers = true;
  let importNode = true;
  let importPython = true;
  let importEnvVars = true;
  let dryRun = true;
  let isExporting = false;
  let isImporting = false;
  let isLoading = false;
  let activeTab: 'export' | 'import' | 'saved' = 'export';
  let importResult: ImportResult | null = null;

  async function loadExports() {
    isLoading = true;
    try {
      exportList = await listExports();
    } catch (error) {
      console.error('Failed to load exports:', error);
    } finally {
      isLoading = false;
    }
  }

  async function handleExport() {
    if (!exportName.trim()) {
      alert('请输入配置名称');
      return;
    }
    isExporting = true;
    try {
      await exportEnvironment(
        exportName,
        exportDescription || undefined,
        includeContainers,
        includeNode,
        includePython,
        includeEnvVars
      );
      exportName = '';
      exportDescription = '';
      await loadExports();
      alert('导出成功！');
    } catch (error) {
      alert(`导出失败: ${error}`);
    } finally {
      isExporting = false;
    }
  }

  async function handleImport() {
    if (!importFilePath.trim()) {
      alert('请选择配置文件路径');
      return;
    }
    isImporting = true;
    try {
      importResult = await importEnvironment(
        importFilePath,
        importContainers,
        importNode,
        importPython,
        importEnvVars,
        dryRun
      );
    } catch (error) {
      importResult = {
        success: false,
        message: `导入失败: ${error}`,
        containers_imported: 0,
        packages_installed: 0,
        errors: [`${error}`]
      };
    } finally {
      isImporting = false;
    }
  }

  async function handleDelete(filePath: string) {
    if (confirm('确定要删除这个配置文件吗？')) {
      try {
        await deleteExport(filePath);
        await loadExports();
      } catch (error) {
        console.error('Failed to delete export:', error);
      }
    }
  }

  function handleImportFromFile(filePath: string) {
    importFilePath = filePath;
    activeTab = 'import';
  }

  function formatSize(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  function isActive(tab: string) {
    return activeTab === tab;
  }

  onMount(() => {
    loadExports();
  });
</script>

<div class="p-6 space-y-6">
  <div class="flex items-center gap-3 mb-6">
    <Package class="w-8 h-8 text-primary-500" />
    <div>
      <h1 class="text-2xl font-bold text-white">配置管理</h1>
      <p class="text-dark-400">导出和导入环境配置，快速在不同机器间迁移开发环境</p>
    </div>
  </div>

  <div class="flex gap-1 mb-6">
    <button
      on:click={() => (activeTab = 'export')}
      class="px-4 py-2 rounded-lg font-medium transition-all {isActive('export') ? 'bg-primary-500 shadow-lg shadow-primary-500/30 text-white' : 'text-dark-300 hover:bg-dark-700/50'}"
    >
      <Download class="w-4 h-4 inline mr-2" />
      导出
    </button>
    <button
      on:click={() => (activeTab = 'import')}
      class="px-4 py-2 rounded-lg font-medium transition-all {isActive('import') ? 'bg-primary-500 shadow-lg shadow-primary-500/30 text-white' : 'text-dark-300 hover:bg-dark-700/50'}"
    >
      <Upload class="w-4 h-4 inline mr-2" />
      导入
    </button>
    <button
      on:click={() => (activeTab = 'saved')}
      class="px-4 py-2 rounded-lg font-medium transition-all {isActive('saved') ? 'bg-primary-500 shadow-lg shadow-primary-500/30 text-white' : 'text-dark-300 hover:bg-dark-700/50'}"
    >
      <Settings class="w-4 h-4 inline mr-2" />
      已保存
    </button>
  </div>

  {#if isActive('export')}
    <div class="glass-card rounded-2xl border border-dark-700/50 p-6 space-y-6">
      <div class="space-y-4">
        <div>
          <label class="block text-sm font-medium text-dark-300 mb-2">配置名称 *</label>
          <input
            bind:value={exportName}
            type="text"
            placeholder="例如：my-project-env"
            class="w-full px-4 py-3 bg-dark-800/50 border border-dark-600 rounded-lg text-white placeholder-dark-500 focus:outline-none focus:border-primary-500 transition-colors"
          />
        </div>
        <div>
          <label class="block text-sm font-medium text-dark-300 mb-2">描述</label>
          <textarea
            bind:value={exportDescription}
            placeholder="可选：描述此配置的用途和包含的内容"
            rows={3}
            class="w-full px-4 py-3 bg-dark-800/50 border border-dark-600 rounded-lg text-white placeholder-dark-500 focus:outline-none focus:border-primary-500 transition-colors resize-none"
          />
        </div>

        <div class="space-y-3">
          <label class="block text-sm font-medium text-dark-300 mb-2">包含内容</label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={includeContainers} class="w-4 h-4 text-primary-500 rounded" />
            <Box class="w-5 h-5 text-primary-400" />
            <div>
              <span class="text-white font-medium">Docker 容器</span>
              <p class="text-dark-400 text-sm">包括容器配置、端口映射、环境变量</p>
            </div>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={includeNode} class="w-4 h-4 text-primary-500 rounded" />
            <Code2 class="w-5 h-5 text-success-500" />
            <div>
              <span class="text-white font-medium">Node.js 环境</span>
              <p class="text-dark-400 text-sm">版本和全局 npm 包</p>
            </div>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={includePython} class="w-4 h-4 text-primary-500 rounded" />
            <Settings2 class="w-5 h-5 text-warning-500" />
            <div>
              <span class="text-white font-medium">Python 环境</span>
              <p class="text-dark-400 text-sm">版本和 pip 包列表</p>
            </div>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={includeEnvVars} class="w-4 h-4 text-primary-500 rounded" />
            <Settings class="w-5 h-5 text-danger-500" />
            <div>
              <span class="text-white font-medium">环境变量</span>
              <p class="text-dark-400 text-sm">PATH、HOME 等关键环境变量</p>
            </div>
          </label>
        </div>
      </div>

      <button
        on:click={handleExport}
        disabled={isExporting || !exportName.trim()}
        class="w-full py-3 px-6 bg-primary-500 hover:bg-primary-600 disabled:opacity-50 disabled:cursor-not-allowed text-white font-medium rounded-lg transition-all flex items-center justify-center gap-2"
      >
        <Download class="w-5 h-5" />
        {isExporting ? '导出中...' : '导出配置'}
      </button>
    </div>
  {/if}

  {#if isActive('import')}
    <div class="glass-card rounded-2xl border border-dark-700/50 p-6 space-y-6">
      <div class="space-y-4">
        <div>
          <label class="block text-sm font-medium text-dark-300 mb-2">配置文件路径 *</label>
          <input
            bind:value={importFilePath}
            type="text"
            placeholder="例如：/path/to/config.json"
            class="w-full px-4 py-3 bg-dark-800/50 border border-dark-600 rounded-lg text-white placeholder-dark-500 focus:outline-none focus:border-primary-500 transition-colors"
          />
        </div>

        <div class="space-y-3">
          <label class="block text-sm font-medium text-dark-300 mb-2">导入选项</label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={dryRun} class="w-4 h-4 text-primary-500 rounded" />
            <Play class="w-5 h-5 text-warning-500" />
            <div>
              <span class="text-white font-medium">试运行</span>
              <p class="text-dark-400 text-sm">仅模拟导入，不实际执行</p>
            </div>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={importContainers} class="w-4 h-4 text-primary-500 rounded" />
            <Box class="w-5 h-5 text-primary-400" />
            <span class="text-white font-medium">导入容器</span>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={importNode} class="w-4 h-4 text-primary-500 rounded" />
            <Code2 class="w-5 h-5 text-success-500" />
            <span class="text-white font-medium">导入 Node.js 环境</span>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={importPython} class="w-4 h-4 text-primary-500 rounded" />
            <Settings2 class="w-5 h-5 text-warning-500" />
            <span class="text-white font-medium">导入 Python 环境</span>
          </label>
          <label class="flex items-center gap-3 p-3 bg-dark-800/30 rounded-lg cursor-pointer hover:bg-dark-800/50 transition-colors">
            <input type="checkbox" bind:checked={importEnvVars} class="w-4 h-4 text-primary-500 rounded" />
            <Settings class="w-5 h-5 text-danger-500" />
            <span class="text-white font-medium">导入环境变量</span>
          </label>
        </div>

        {#if importResult}
          <div
            class="p-4 rounded-lg border {importResult.success ? 'bg-success-500/10 border-success-500/20' : 'bg-danger-500/10 border-danger-500/20'}"
          >
            <div class="flex items-center gap-2 mb-2">
              <span
                class="font-medium {importResult.success ? 'text-success-500' : 'text-danger-500'}"
              >
                {importResult.message}
              </span>
            </div>
            <div class="text-sm text-dark-300 space-y-1">
              <div>容器: {importResult.containers_imported}</div>
              <div>软件包: {importResult.packages_installed}</div>
              {#if importResult.errors.length > 0}
                <div class="text-danger-400">
                  错误: {importResult.errors.join(', ')}
                </div>
              {/if}
            </div>
          </div>
        {/if}
      </div>

      <button
        on:click={handleImport}
        disabled={isImporting || !importFilePath.trim()}
        class="w-full py-3 px-6 bg-success-500 hover:bg-success-600 disabled:opacity-50 disabled:cursor-not-allowed text-white font-medium rounded-lg transition-all flex items-center justify-center gap-2"
      >
        <Upload class="w-5 h-5" />
        {isImporting ? '导入中...' : '导入配置'}
      </button>
    </div>
  {/if}

  {#if isActive('saved')}
    <div class="glass-card rounded-2xl border border-dark-700/50 p-6">
      {#if isLoading}
        <div class="flex items-center justify-center py-12">
          <div class="animate-spin rounded-full h-8 w-8 border-b-2 border-primary-500" />
        </div>
      {:else if exportList.length === 0}
        <div class="text-center py-12 text-dark-400">
          <Package class="w-16 h-16 mx-auto mb-4 opacity-50" />
          <p>暂无保存的配置</p>
          <p class="text-sm mt-2">导出一个配置开始使用</p>
        </div>
      {:else}
        <div class="space-y-3">
          {#each exportList as item}
            <div class="flex items-center justify-between p-4 bg-dark-800/30 rounded-lg hover:bg-dark-800/50 transition-colors">
              <div class="flex items-center gap-3">
                <div class="w-10 h-10 rounded-lg bg-primary-500/20 flex items-center justify-center">
                  <Package class="w-5 h-5 text-primary-500" />
                </div>
                <div>
                  <div class="font-medium text-white">{item.filename}</div>
                  <div class="text-sm text-dark-400">{formatSize(item.size)}</div>
                </div>
              </div>
              <div class="flex items-center gap-2">
                <button
                  on:click={() => handleImportFromFile(item.path)}
                  class="p-2 text-success-500 hover:bg-success-500/10 rounded-lg transition-colors"
                  title="导入"
                >
                  <Upload class="w-5 h-5" />
                </button>
                <button
                  on:click={() => handleDelete(item.path)}
                  class="p-2 text-danger-500 hover:bg-danger-500/10 rounded-lg transition-colors"
                  title="删除"
                >
                  <Trash2 class="w-5 h-5" />
                </button>
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
