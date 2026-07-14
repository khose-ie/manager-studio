<script>
    let {
        items = [
            {
                author: "Elliot Fu",
                avatar: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                link: "/",
                action: "changed the status",
                datetime: "1 Hour Ago",
                prev: { label: "New", color: "gray", icon: "fa-solid fa-arrow" },
                current: { label: "To do", color: "pink", icon: "fa-solid fa-arrow" },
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
                    <div class="date">at: {item.datetime}</div>
                </div>
                <div class="extra text">
                    <span class="text">
                        {#if item.prev.icon !== undefined}
                            <i class={item.prev.icon}></i>
                        {:else}
                            <div class="ui mini {item.prev.color} empty circular label"></div>
                        {/if}
                        <span class="text" style="padding-left: 0.1rem;">{item.prev.label}</span>
                    </span>
                    <i class="fa-solid fa-arrow-right-long"></i>
                    <span class="text">
                        <div class="ui mini {item.current.color} empty circular label"></div>
                        <span class="text" style="padding-left: 0.1rem;">{item.current.label}</span>
                    </span>
                </div>
                <div class="meta"></div>
            </div>
        </div>
    {/each}
</div>
