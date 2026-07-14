<script>
    let {
        items = [
            {
                avatar: "https://fomantic-ui.com/images/avatar/small/matt.jpg",
                author: "Matt",
                datatime: "Today at 5:42PM",
                content: "How artistic!",
                replies: undefined,
            },
            {
                avatar: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
                author: "Matt",
                datatime: "Today at 5:42PM",
                content:
                    "This has been very useful for my research. Thanks as well! Elliot you are always",
                replies: [
                    {
                        avatar: "https://fomantic-ui.com/images/avatar/small/matt.jpg",
                        author: "Matt",
                        datatime: "Today at 5:42PM",
                        content: "How artistic!",
                    },
                ],
            },
            {
                avatar: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
                author: "Matt",
                datatime: "Today at 5:42PM",
                content: "How artistic!",
                replies: undefined,
            },
        ],
    } = $props();
</script>

<div class="ui comments">
    {#each items as item, index}
        <div class="comment">
            <span class="avatar"><img src={item.avatar} alt="avatar" /></span>
            <div class="content">
                <span class="author">{item.author}</span>
                <div class="metadata"><span class="date">{item.datatime}</span></div>
                <div class="text">{item.content}</div>
                <!-- svelte-ignore a11y_missing_attribute -->
                <div class="actions">
                    <a class="reply">Edit</a>
                    <a class="reply">Reply</a>
                </div>
            </div>

            {#if item.replies !== undefined}
                <div class="comments">
                    {#each item.replies as reply, index}
                        <div class="comment">
                            <span class="avatar"><img src={reply.avatar} alt="avatar" /></span>
                            <div class="content">
                                <span class="author">{reply.author}</span>
                                <div class="metadata">
                                    <span class="date">{reply.datatime}</span>
                                </div>
                                <div class="text">{reply.content}</div>
                                <!-- svelte-ignore a11y_missing_attribute -->
                                <div class="actions">
                                    <a class="reply">Edit</a>
                                </div>
                            </div>
                        </div>
                    {/each}
                </div>
            {/if}
        </div>
    {/each}

    <form class="ui reply form">
        <div class="field">
            <textarea></textarea>
        </div>
        <div style="text-align: right;">
            <div class="ui primary labeled submit icon button" style="">
                <i class="icon edit"></i> Submit
            </div>
        </div>
    </form>
</div>
