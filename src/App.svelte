<script lang="ts">
  import { currentRoute } from '@/stores/appStore';
  import Sidebar from '@/components/Sidebar.svelte';
  import ErrorToast from '@/components/ErrorToast.svelte';
  import Dashboard from '@/pages/Dashboard.svelte';
  import Containers from '@/pages/Containers.svelte';
  import NodeVersions from '@/pages/NodeVersions.svelte';
  import PythonVersions from '@/pages/PythonVersions.svelte';
  import Monitor from '@/pages/Monitor.svelte';
  import Config from '@/pages/Config.svelte';
  import TerminalPage from '@/pages/Terminal.svelte';

  let sidebarCollapsed = false;
</script>

<div class="h-screen flex overflow-hidden">
  <Sidebar bind:collapsed={sidebarCollapsed} />

  <main class="flex-1 overflow-y-auto">
    {#if $currentRoute === '/'}
      <Dashboard />
    {:else if $currentRoute === '/containers'}
      <Containers />
    {:else if $currentRoute === '/versions/node'}
      <NodeVersions />
    {:else if $currentRoute === '/versions/python'}
      <PythonVersions />
    {:else if $currentRoute === '/monitor'}
      <Monitor />
    {:else if $currentRoute === '/config'}
      <Config />
    {:else if $currentRoute === '/terminal'}
      <TerminalPage />
    {:else}
      <Dashboard />
    {/if}
  </main>

  <ErrorToast />
</div>
