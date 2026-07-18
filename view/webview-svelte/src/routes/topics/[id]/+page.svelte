<script>
    import { goto } from "$app/navigation";
    import { page } from "$app/state";
    import { ClickEvent } from "$lib/events/clickEvent";
    import Topic from "./Topic.svelte";

    let clickEvent = new ClickEvent();

    let url = page.url.pathname;
    let last_url = url.substring(0, url.lastIndexOf("/"));
    let id = $state(parseInt(url.substring(url.lastIndexOf("/") + 1)));

    $effect(() => {
        url = page.url.pathname;
        last_url = url.substring(0, url.lastIndexOf("/"));
        id = parseInt(url.substring(url.lastIndexOf("/") + 1));
    });

    let datas = [
        {
            id: 0,
            summary: "Topic 1############",
            status: 1,
            priority: 0,
            assignee: 2,
            createTime: "2022-01-01",
            updateTime: "2022-06-02",
        },
        {
            id: 1,
            summary: "Topic 2############",
            status: 1,
            priority: 0,
            assignee: 2,
            createTime: "2024-06-01",
            updateTime: "2024-06-02",
        },
        {
            id: 2,
            summary: "Topic 3############",
            status: 3,
            priority: 4,
            assignee: 2,
            createTime: "2025-07-11",
            updateTime: "2026-09-22",
        },
    ];
</script>

<!-- This section handles global click events on the body element.
     It checks if a click occurred outside the component and disables the menu visibility if necessary.
     It also initializes the click event state after each click on the body. -->
<svelte:body
    onclick={() =>
        page.url.pathname === url &&
        (clickEvent.clickedOutside()
            ? goto(last_url, { noScroll: true })
            : clickEvent.initialize())}
/>

<!-- This section handles global keydown events on the window object.
     It listens for the "Enter" key and disables the menu visibility when the key is pressed. -->
<svelte:window
    onkeydown={(e) =>
        page.url.pathname === url &&
        (e.key === "Enter" && clickEvent.clickedOutside()
            ? goto(last_url, { noScroll: true })
            : clickEvent.initialize())}
/>

<div
    role="button"
    tabindex="-1"
    onclick={() => clickEvent.setClickedInside()}
    onkeydown={(e) => e.key === "Enter" && clickEvent.setClickedInside()}
>
    <Topic data={datas[id - 1]} />
</div>
