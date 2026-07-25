<script>
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import { tasksSearch } from "$lib/api";
    import { ClickEvent } from "$lib/events/clickEvent";
    import Task from "./Task.svelte";

    let { data } = $props();

    let clickEvent = new ClickEvent();

    let url = page.url.pathname;
    $effect(() => {
        url = page.url.pathname;
    });

    let last_url = $state(url.substring(0, url.lastIndexOf("/")));
</script>

<!-- This section handles global click events on the body element.
     It checks if a click occurred outside the component and disables the menu visibility if necessary.
     It also initializes the click event state after each click on the body. -->
<svelte:body
    onclick={() =>
        page.url.pathname === url &&
        (clickEvent.clickedInside() ? clickEvent.initialize() : goto(last_url, { noScroll: true }))}
/>

<!-- This section handles global keydown events on the window object.
     It listens for the "Enter" key and disables the menu visibility when the key is pressed. -->
<svelte:window
    onkeydown={(e) =>
        page.url.pathname === url &&
        e.key === "Enter" &&
        (clickEvent.clickedInside() ? clickEvent.initialize() : goto(last_url, { noScroll: true }))}
/>

<div
    role="button"
    tabindex="-1"
    onclick={() => clickEvent.setInsideClick()}
    onkeydown={(e) => e.key === "Enter" && clickEvent.setInsideClick()}
>
    <Task data={data.task} />
</div>
