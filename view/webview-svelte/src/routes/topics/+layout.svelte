<script>
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import TopicSpace from "./TopicSpace.svelte";

    let { children } = $props();

    const layout_path = "/topics";
</script>

<!-- This section handles global click events on the body element.
     It checks if a click occurred outside the component and disables the menu visibility if necessary.
     It also initializes the click event state after each click on the body. -->
<!-- <svelte:body
    onclick={() => page.url.pathname !== layout_path && goto(layout_path, { noScroll: true })}
/> -->

<!-- This section handles global keydown events on the window object.
     It listens for the "Escape" key and disables the menu visibility when the key is pressed. -->
<svelte:window
    onkeydown={(e) => {
        switch (e.key) {
            case "Escape":
                page.url.pathname !== layout_path && goto(layout_path, { noScroll: true });
                break;
        }
    }}
/>

<TopicSpace />
{@render children()}
