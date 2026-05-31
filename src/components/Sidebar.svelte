<script lang="ts">
  import { LayoutDashboard, Box, Code2, Activity, ChevronLeft, ChevronRight, Package, Terminal } from 'lucide-svelte';
  import { currentRoute } from '@/stores/appStore';

  export let collapsed = false;

  const navItems = [
    { path: '/', name: '仪表盘', icon: LayoutDashboard },
    { path: '/containers', name: '容器管理', icon: Box },
    { path: '/versions/node', name: 'Node.js', icon: Code2 },
    { path: '/versions/python', name: 'Python', icon: Code2 },
    { path: '/monitor', name: '资源监控', icon: Activity },
    { path: '/config', name: '配置管理', icon: Package },
    { path: '/terminal', name: '终端', icon: Terminal }
  ];

  function navigate(path: string) {
    $currentRoute = path;
  }
</script>

<aside
  class="h-full bg-dark-800/80 backdrop-blur-xl border-r border-dark-700/50 flex flex-col transition-all duration-300"
  style="width: {collapsed ? '72px' : '256px'};"
>
  <div class="p-4 border-b border-dark-700/50 flex items-center justify-between">
    {#if !collapsed}
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-gradient-to-br from-primary-500 to-primary-700 flex items-center justify-center">
          <Box class="w-5 h-5 text-white" />
        </div>
        <div>
          <h1 class="font-bold text-white">DevBox</h1>
          <p class="text-xs text-dark-400">Local Env Manager</p>
        </div>
      </div>
    {/if}
    <button
      class="p-2 rounded-lg hover:bg-dark-700/50 transition-colors text-dark-400 hover:text-white"
      on:click={() => collapsed = !collapsed}
    >
      {#if !collapsed}
        <ChevronLeft class="w-5 h-5" />
      {:else}
        <ChevronRight class="w-5 h-5" />
      {/if}
    </button>
  </div>

  <nav class="flex-1 p-3 space-y-1 overflow-y-auto">
    {#each navItems as item}
      <button
        class="nav-item w-full text-left"
        class:active="{$currentRoute === item.path}"
        on:click={() => navigate(item.path)}
      >
        <svelte:component this={item.icon} class="w-5 h-5 flex-shrink-0" />
        {#if !collapsed}
          <span>{item.name}</span>
        {/if}
      </button>
    {/each}
  </nav>

  {#if !collapsed}
    <div class="p-4 border-t border-dark-700/50">
      <div class="text-xs text-dark-500">v0.2.0</div>
    </div>
  {/if}
</aside>
