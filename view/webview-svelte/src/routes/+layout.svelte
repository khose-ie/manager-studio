<script>
    import SideMenu from '$lib/components/SideMenu.svelte';
	let { children } = $props();
</script>

<SideMenu/>
<div class="ui left-menu-content">{@render children()}</div>
