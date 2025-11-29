# Backend Actix

A Rust backend application using Actix Web and SeaORM with SQLite.

## Setup

### Environment Configuration

Copy the example environment file:

```bash
cp .env.example .env
```

### Database

This project uses SQLite as the database and SeaORM for database operations.

## Running the Application

We use `bacon` to run the program:

```bash
bacon
```

## Database Migrations

### Creating a New Migration

```bash
sea-orm-cli migrate generate <migration_name>
```

### Running Migrations

```bash
sea-orm-cli migrate up
```

### Rolling Back Migrations

```bash
sea-orm-cli migrate down
```

## Entity Generation

Generate entities from the database schema with Serde support:

```bash
sea-orm-cli generate entity -o src/entities --with-serde both
```

Options:
- `-o src/entities`: Output directory for generated entities
- `--with-serde both`: Enable Serde serialization and deserialization
