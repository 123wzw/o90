<script lang="ts">
  import { getStateColor, getStateLabel } from '@/utils/format';

  export let state: string;
  export let showDot = true;
</script>

<span class="badge {getStateColor(state)}">
  {#if showDot}
    <span class="badge-dot bg-current" class:animate-pulse="{state === 'running'}"></span>
  {/if}
  {getStateLabel(state)}
</span>
