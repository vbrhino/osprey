SET NOCOUNT ON;
IF DB_ID('demo_shop') IS NULL CREATE DATABASE demo_shop;
GO
USE demo_shop;
GO
DROP VIEW IF EXISTS sales.v_order_totals; DROP PROCEDURE IF EXISTS sales.top_customers;
DROP TABLE IF EXISTS sales.order_lines; DROP TABLE IF EXISTS sales.orders; DROP TABLE IF EXISTS sales.products; DROP TABLE IF EXISTS sales.customers;
GO
IF SCHEMA_ID('sales') IS NULL EXEC('CREATE SCHEMA sales');
GO
CREATE TABLE sales.customers (id INT IDENTITY PRIMARY KEY, name NVARCHAR(100) NOT NULL, city NVARCHAR(60), email VARCHAR(120), created_at DATETIME2 DEFAULT SYSUTCDATETIME());
CREATE TABLE sales.products (id INT IDENTITY PRIMARY KEY, sku VARCHAR(20) UNIQUE, name NVARCHAR(100), price DECIMAL(10,2), category NVARCHAR(40));
CREATE TABLE sales.orders (id INT IDENTITY PRIMARY KEY, customer_id INT NOT NULL REFERENCES sales.customers(id), ordered_at DATETIME2 NOT NULL, status VARCHAR(12) NOT NULL);
CREATE TABLE sales.order_lines (order_id INT REFERENCES sales.orders(id), product_id INT REFERENCES sales.products(id), qty INT NOT NULL, PRIMARY KEY(order_id, product_id));
CREATE INDEX ix_orders_customer ON sales.orders(customer_id);
GO
DECLARE @cities TABLE(i INT, c NVARCHAR(60)); INSERT @cities VALUES (0,N'Gent'),(1,N'Antwerpen'),(2,N'Brussel'),(3,N'Leuven'),(4,N'Brugge'),(5,N'Liège'),(6,N'Namur');
;WITH n AS (SELECT TOP 2000 ROW_NUMBER() OVER (ORDER BY (SELECT 1)) k FROM sys.all_objects a CROSS JOIN sys.all_objects b)
INSERT sales.customers(name, city, email) SELECT CONCAT(N'Klant ', k), (SELECT c FROM @cities WHERE i = k % 7), CONCAT('klant', k, '@example.com') FROM n;
INSERT sales.products(sku,name,price,category) VALUES ('BK-001',N'Fiets city',549.00,N'Fietsen'),('BK-002',N'Racefiets',1299.00,N'Fietsen'),('HL-010',N'Helm',59.95,N'Accessoires'),('LK-020',N'Slot',34.50,N'Accessoires'),('LT-030',N'Lampjes set',24.99,N'Accessoires'),('BT-040',N'Binnenband',7.95,N'Onderdelen'),('KT-050',N'Ketting',19.90,N'Onderdelen'),('ZD-060',N'Zadel',44.00,N'Onderdelen');
;WITH n AS (SELECT TOP 50000 ROW_NUMBER() OVER (ORDER BY (SELECT 1)) k FROM sys.all_objects a CROSS JOIN sys.all_objects b)
INSERT sales.orders(customer_id, ordered_at, status) SELECT 1 + k % 2000, DATEADD(MINUTE, -k*13, '2026-11-10'), CHOOSE(1 + k % 4,'open','paid','shipped','cancelled') FROM n;
INSERT sales.order_lines(order_id, product_id, qty) SELECT o.id, 1 + o.id % 8, 1 + o.id % 3 FROM sales.orders o;
INSERT sales.order_lines(order_id, product_id, qty) SELECT o.id, 1 + (o.id+3) % 8, 1 FROM sales.orders o WHERE o.id % 3 = 0;
GO
CREATE VIEW sales.v_order_totals AS SELECT o.id order_id, o.customer_id, o.status, SUM(l.qty * p.price) total FROM sales.orders o JOIN sales.order_lines l ON l.order_id = o.id JOIN sales.products p ON p.id = l.product_id GROUP BY o.id, o.customer_id, o.status;
GO
CREATE PROCEDURE sales.top_customers @n INT = 10 AS SELECT TOP (@n) c.name, c.city, SUM(t.total) revenue FROM sales.v_order_totals t JOIN sales.customers c ON c.id = t.customer_id WHERE t.status <> 'cancelled' GROUP BY c.name, c.city ORDER BY revenue DESC;
GO
SELECT (SELECT COUNT(*) FROM sales.customers) customers, (SELECT COUNT(*) FROM sales.orders) orders, (SELECT COUNT(*) FROM sales.order_lines) lines;
