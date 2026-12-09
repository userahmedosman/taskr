CREATE TABLE tasks(
    id BIGSERIAL Primary Key,
    title TEXT Not Null,
    done BOOLEAN Not Null Default False

)