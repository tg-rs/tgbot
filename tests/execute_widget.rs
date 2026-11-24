#![allow(missing_docs)]

use tgbot::types::*;

mod cx;

use cx::Cx;

#[tokio::test]
async fn execute() {
    let mut cx = Cx::new().await;

    cx.execute_batch([
        ("answer-widget-query-base", AnswerWidgetQuery::new("qid"), |x| {
            assert!(x)
        }),
        (
            "answer-widget-query-full",
            AnswerWidgetQuery::new("qid").with_data("data"),
            |x| assert!(x),
        ),
    ])
    .await;
    cx.execute_batch([
        (
            "edit-message-widget-data-base",
            EditMessageWidgetData::for_chat_message(1, 2),
            |x| assert!(x),
        ),
        (
            "edit-message-widget-data-full",
            EditMessageWidgetData::for_inline_message("id")
                .with_public_data("pub-data")
                .with_chat_data("chat-data"),
            |x| assert!(x),
        ),
    ])
    .await;
    cx.execute_batch([
        (
            "edit-shared-widget-data-base",
            EditSharedWidgetData::new("wid", "pub-data"),
            |x| assert!(x),
        ),
        (
            "edit-shared-widget-data-full",
            EditSharedWidgetData::new("wid", "pub-data").with_cache_time(5),
            |x| assert!(x),
        ),
    ])
    .await;
    cx.execute_batch([
        ("send-shared-widget-base", SendSharedWidget::new(1, "wid"), |x| {
            assert_eq!(x.id, 1);
            let MessageData::Widget(MessageDataAttachment { data, caption }) = x.data else {
                panic!("not a widget")
            };
            assert!(caption.is_none());
            assert_eq!(data.id.unwrap(), "wid");
            assert_eq!(data.width.unwrap(), 100);
            assert_eq!(data.height.unwrap(), 100);
            assert_eq!(data.html, "code");
            assert_eq!(data.public_data.unwrap(), "test");
            assert_eq!(data.chat_data.unwrap(), "test");
        }),
        (
            "send-shared-widget-full",
            SendSharedWidget::new(1, "wid")
                .with_allow_paid_broadcast(true)
                .with_caption("test")
                .with_chat_data("test")
                .with_disable_notification(false)
                .with_message_effect_id("test")
                .with_message_thread_id(2)
                .with_protect_content(true)
                .with_reply_markup(ForceReply::new(true))
                .with_reply_parameters(ReplyParameters::default())
                .with_show_caption_above_media(true),
            |x| assert_eq!(x.id, 1),
        ),
    ])
    .await;
    cx.execute_batch([
        ("send-widget-base", SendWidget::new(1, "code"), |x| {
            assert_eq!(x.id, 1);
            let MessageData::Widget(MessageDataAttachment { data, caption }) = x.data else {
                panic!("not a widget")
            };
            assert!(caption.is_none());
            assert!(data.id.is_none());
            assert!(data.width.is_none());
            assert!(data.height.is_none());
            assert_eq!(data.html, "code");
            assert!(data.public_data.is_none());
            assert!(data.chat_data.is_none());
        }),
        (
            "send-widget-full",
            SendWidget::new(1, "code")
                .with_allow_paid_broadcast(true)
                .with_allow_queries(true)
                .with_caption("test")
                .with_chat_data("test")
                .with_disable_notification(false)
                .with_height(100)
                .with_is_shared(true)
                .with_message_effect_id("test")
                .with_message_thread_id(2)
                .with_protect_content(true)
                .with_public_data("test")
                .with_reply_markup(ForceReply::new(true))
                .with_reply_parameters(ReplyParameters::default())
                .with_show_caption_above_media(true)
                .with_width(100),
            |x| assert_eq!(x.id, 1),
        ),
    ])
    .await;
}
