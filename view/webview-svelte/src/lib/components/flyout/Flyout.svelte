<script>
    import { fly } from "svelte/transition";

    let { children, visible = false } = $props();

    /**
     * @brief Represents the visibility state of the dropdown menu.
     * This state determines whether the dropdown menu is currently visible or hidden.
     */
    let status = $state({ visible: false });
    // $effect(() => setVisibleState(visible));

    /**
     * @brief Disables the visibility of the menu.
     * This function sets the menu visibility state to hidden, effectively closing the menu if it
     * is currently open.
     * @param {boolean} visible
     */
    function setVisibleState(visible) {
        status.visible = visible;
    }
</script>

<div
    class="ui five wide flyout right overlay {visible ? 'visible' : ''}"
    style="min-width: 600px;"
    in:fly={{ x: 200 }}
    out:fly={{ x: 200 }}
>
    {@render children()}
</div>
