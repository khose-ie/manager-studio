<script lang="ts">
  import { goto } from '$app/navigation';
</script>

<main style="padding: 16px;">
  <slot />
</main>

<h1>Manager Studio</h1>

<button on:click={() => goto('/tasks')}>
  Go to Tasks
</button>
