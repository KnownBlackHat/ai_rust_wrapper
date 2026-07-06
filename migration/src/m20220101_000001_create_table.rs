use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {

        manager
            .create_table(
                Table::create()
                    .table(Session::Table)
                    .if_not_exists()
                    .col(string(Session::Id))
                    .to_owned()
            )
            .await?;

        manager
            .create_table(
                Table::create()
                .table(Chat::Table)
                .if_not_exists()
                .col(pk_auto(Chat::Id))
                .col(string(Chat::Session_Id))
                .col(text(Chat::Text))
                .foreign_key(
                    ForeignKey::create()
                    .name("fk_chat_session_id")
                    .from(Chat::Table, Chat::Session_Id)
                    .to(Session::Table, Session::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    )
                .to_owned()
                ).await?;

        manager.
            create_index(
                Index::create()
                .if_not_exists()
                .name("idx-chat-sess-id")
                .table(Chat::Table)
                .col(Chat::Session_Id)
                .to_owned()
                ).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Chat::Table).to_owned())
            .await?;

        manager.drop_index(Index::drop().name("idx-chat-sess-id").to_owned()).await?;

        manager
            .drop_table(Table::drop().table(Session::Table).to_owned())
            .await?;

        Ok(())
    }
}

// session(id) -> chat(id, session_id, text)
#[derive(DeriveIden)]
enum Session {
    Table,
    Id,
}

#[derive(DeriveIden)]
enum Chat {
    Table,
    Id,
    Session_Id,
    Text,
}



