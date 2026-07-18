<script>
    let {
        items = [
            {
                avatar: "https://fomantic-ui.com/images/avatar/small/matt.jpg",
                author: "Matt",
                datatime: "Today at 5:42PM",
                content: "How artistic!",
                replies: undefined,
                actions: [
                    {
                        summary: "Let someone to do something as the actions",
                        assignee: "Jack",
                        dueTime: "2029-06-25",
                        closed: false,
                    },
                    {
                        summary: "Let someone to do something as the actions",
                        assignee: "Jack",
                        dueTime: "2029-06-25",
                        closed: true,
                    },
                ],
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

                {#if item.actions !== undefined}
                    <div class="ui list">
                        {#each item.actions as action, actionIndex}
                            <div class="item">
                                <i
                                    class="{action.closed ? 'check' : ''} square outline icon"
                                    role="button"
                                    tabindex="0"
                                    onclick={() => {
                                        action.closed = !action.closed;
                                        console.log("action.closed:", action.closed);
                                    }}
                                    onkeydown={(e) => {
                                        if (e.key === "Enter") action.closed = !action.closed;
                                    }}
                                ></i>
                                <div class="content">
                                    <span class="header">{action.summary}</span>
                                    <div class="description">
                                        {action.assignee}, due to {action.dueTime}
                                    </div>
                                </div>
                            </div>
                        {/each}
                    </div>
                {/if}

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
