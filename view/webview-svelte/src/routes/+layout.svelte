<script>
    import SideMenu from '$lib/components/SideMenu.svelte';
	let { children } = $props();
</script>

<SideMenu/>
<div class="ui" style="margin-top: 2rem; margin-left: 16rem; margin-right: 1rem;">{@render children()}</div>
