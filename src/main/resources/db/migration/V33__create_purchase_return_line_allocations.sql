-- Allocations for purchase returns: maps returned quantities to warehouses.

CREATE TABLE `purchase_return_line_allocations` (
  `id` binary(16) NOT NULL,
  `purchase_return_line_id` binary(16) NOT NULL,
  `warehouse_id` binary(16) NOT NULL,
  `allocated` decimal(15,4) NOT NULL,
  `company_id` binary(16) NOT NULL DEFAULT 0x92000000000000000000000000000001,
  PRIMARY KEY (`id`),
  KEY `idx_prla_line` (`purchase_return_line_id`),
  KEY `idx_prla_warehouse` (`warehouse_id`),
  KEY `fk_prla_company` (`company_id`),
  CONSTRAINT `fk_prla_company` FOREIGN KEY (`company_id`) REFERENCES `companies` (`id`),
  CONSTRAINT `fk_prla_line` FOREIGN KEY (`purchase_return_line_id`) REFERENCES `purchase_return_lines` (`id`) ON DELETE CASCADE,
  CONSTRAINT `fk_prla_warehouse` FOREIGN KEY (`warehouse_id`) REFERENCES `warehouses` (`id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;
