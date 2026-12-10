ALTER TABLE warehouse_stock
    ADD COLUMN minimum_stock DECIMAL(15,4) NOT NULL DEFAULT 0.0000 AFTER reserved;
