<script>
    let {
        items = [
            {
                author: "Elliot Fu",
                avatar: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                link: "/",
                action: "changed the status",
                datetime: "1 Hour Ago",
                prev: {
                    label: "New",
                    color: "gray",
                    icon: "fa-solid fa-angles-up",
                    image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                },
                current: {
                    label: "To do",
                    color: "pink",
                    icon: "fa-solid fa-angles-up",
                    image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                },
            },
            {
                author: "Elliot Fu",
                avatar: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                link: "/",
                action: "added you as a friend",
                datetime: "1 Hour Ago",
                prev: { label: "New", color: "red", icon: "fa-solid fa-angles-up" },
                current: { label: "To do", color: "gray", icon: "fa-solid fa-angle-down" },
            },
            {
                author: "Elliot Fu",
                avatar: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                link: "/",
                action: "added you as a friend",
                datetime: "1 Hour Ago",
                prev: { label: "New", color: "gray", icon: "" },
                current: { label: "To do", color: "pink", icon: "" },
            },
        ],
    } = $props();
</script>

<div class="ui feed">
    {#each items as item}
        <div class="event">
            <div class="label"><img src={item.avatar} alt="avatar" /></div>
            <div class="content">
                <div class="summary">
                    <a class="user" href={item.link}>{item.author}</a>
                    {item.action}
                    <div class="date">{item.datetime}</div>
                </div>
                <div class="extra text">
                    <span class="text">
                        {#if item.prev.image !== undefined}
                            <!-- svelte-ignore a11y_missing_attribute -->
                            <a class="ui image label">
                                <img
                                    class="ui mini avatar image"
                                    src={item.prev.image}
                                    alt="prev"
                                />
                                <span class="text" style="padding-left: 0.1rem;">
                                    {item.current.label}
                                </span>
                            </a>
                        {:else if item.prev.icon !== undefined}
                            <i class={item.prev.icon} style="color: {item.prev.color};"></i>
                            <span class="text" style="padding-left: 0.1rem;">
                                {item.prev.label}
                            </span>
                        {:else}
                            <div class="ui mini {item.prev.color} empty circular label"></div>
                            <span class="text" style="padding-left: 0.1rem;">
                                {item.prev.label}
                            </span>
                        {/if}
                    </span>
                    <span style="padding-left: 1rem; padding-right: 1rem;">
                        <i class="fa-solid fa-arrow-right-long"></i>
                    </span>
                    <span class="text">
                        {#if item.current.image !== undefined}
                            <!-- svelte-ignore a11y_missing_attribute -->
                            <a class="ui image label">
                                <img
                                    class="ui mini avatar image"
                                    src={item.current.image}
                                    alt="current"
                                />
                                <span class="text" style="padding-left: 0.1rem;">
                                    {item.current.label}
                                </span>
                            </a>
                        {:else if item.current.icon !== undefined}
                            <i class={item.current.icon} style="color: {item.current.color};"></i>
                            <span class="text" style="padding-left: 0.1rem;">
                                {item.current.label}
                            </span>
                        {:else}
                            <div class="ui mini {item.current.color} empty circular label"></div>
                            <span class="text" style="padding-left: 0.1rem;">
                                {item.current.label}
                            </span>
                        {/if}
                    </span>
                </div>
                <div class="meta"></div>
            </div>
        </div>
    {/each}
</div>
