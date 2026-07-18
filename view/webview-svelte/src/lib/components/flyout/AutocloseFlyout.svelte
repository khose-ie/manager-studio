<script>
    import { fly } from "svelte/transition";
    import { ClickEvent } from "$lib/events/clickEvent.js";
    import Flyout from "./Flyout.svelte";

    const clickEvent = new ClickEvent();

    let { children, visible = false } = $props();

    /**
     * @brief Represents the visibility state of the dropdown menu.
     * This state determines whether the dropdown menu is currently visible or hidden.
     */
    let status = $state({ visible: false });
    $effect(() => setVisibleState(visible));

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

<!-- Global events listen. -->

<svelte:body
    onclick={() =>
        clickEvent.clickedInside()
            ? clickEvent.initialize()
            : visible === true && setVisibleState(false)}
/>

<svelte:window
    onkeydown={(e) => {
        switch (e.key) {
            case "Escape":
                visible === true && setVisibleState(false);
                break;
            case "Enter":
                clickEvent.clickedInside()
                    ? clickEvent.initialize()
                    : visible === true && setVisibleState(false);
                break;
        }
    }}
/>

<div
    role="button"
    tabindex="-1"
    onclick={() => clickEvent.setClickedInside()}
    onkeydown={(e) => e.key === "Enter" && clickEvent.setClickedInside()}
>
    <Flyout visible={status.visible}>
        {@render children()}
    </Flyout>
</div>
