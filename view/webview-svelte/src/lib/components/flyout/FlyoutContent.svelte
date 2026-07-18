<script>
    let { children, scrollable = false } = $props();
</script>

<div class="{scrollable ? 'scrolling' : ''} content">
    {@render children()}
</div>
