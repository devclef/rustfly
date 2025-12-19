import jsPDF from 'jspdf';
import html2canvas from 'html2canvas';
import { Chart } from 'chart.js';

export interface ExportOptions {
  filename?: string;
  format?: 'png' | 'svg' | 'pdf' | 'csv';
  quality?: number;
  width?: number;
  height?: number;
}

// Export chart as PNG image
export const exportChartAsPNG = async (
  chartRef: React.RefObject<Chart>,
  options: ExportOptions = {}
): Promise<void> => {
  if (!chartRef.current) {
    throw new Error('Chart reference is not available');
  }

  const {
    filename = 'chart',
    quality = 1.0,
    width = 800,
    height = 600,
  } = options;

  const canvas = chartRef.current.canvas;
  const ctx = canvas.getContext('2d');
  
  if (!ctx) {
    throw new Error('Canvas context is not available');
  }

  // Create a new canvas with white background
  const exportCanvas = document.createElement('canvas');
  exportCanvas.width = width;
  exportCanvas.height = height;
  const exportCtx = exportCanvas.getContext('2d');
  
  if (!exportCtx) {
    throw new Error('Export canvas context is not available');
  }

  // Fill with white background
  exportCtx.fillStyle = 'white';
  exportCtx.fillRect(0, 0, width, height);
  
  // Draw the chart
  exportCtx.drawImage(canvas, 0, 0, width, height);

  // Create download link
  exportCanvas.toBlob((blob) => {
    if (!blob) {
      throw new Error('Failed to create image blob');
    }
    
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `${filename}.png`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  }, 'image/png', quality);
};

// Export chart as SVG
export const exportChartAsSVG = async (
  chartRef: React.RefObject<Chart>,
  options: ExportOptions = {}
): Promise<void> => {
  if (!chartRef.current) {
    throw new Error('Chart reference is not available');
  }

  const { filename = 'chart' } = options;

  // Get the chart canvas
  const canvas = chartRef.current.canvas;
  
  // Convert canvas to data URL
  const dataURL = canvas.toDataURL('image/png');
  
  // Create SVG with embedded image
  const svg = `
    <svg xmlns="http://www.w3.org/2000/svg" width="${canvas.width}" height="${canvas.height}">
      <image href="${dataURL}" width="${canvas.width}" height="${canvas.height}"/>
    </svg>
  `;

  // Create download link
  const blob = new Blob([svg], { type: 'image/svg+xml' });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = `${filename}.svg`;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(url);
};

// Export chart as PDF
export const exportChartAsPDF = async (
  chartRef: React.RefObject<Chart>,
  options: ExportOptions = {}
): Promise<void> => {
  if (!chartRef.current) {
    throw new Error('Chart reference is not available');
  }

  const {
    filename = 'chart',
    width = 210, // A4 width in mm
    height = 297, // A4 height in mm
  } = options;

  const canvas = chartRef.current.canvas;
  const imgData = canvas.toDataURL('image/png');

  // Create PDF
  const pdf = new jsPDF({
    orientation: width > height ? 'landscape' : 'portrait',
    unit: 'mm',
    format: 'a4',
  });

  // Calculate dimensions to fit the page
  const pdfWidth = pdf.internal.pageSize.getWidth();
  const pdfHeight = pdf.internal.pageSize.getHeight();
  const imgWidth = canvas.width;
  const imgHeight = canvas.height;
  
  const ratio = Math.min(pdfWidth / imgWidth, pdfHeight / imgHeight);
  const finalWidth = imgWidth * ratio;
  const finalHeight = imgHeight * ratio;
  
  const x = (pdfWidth - finalWidth) / 2;
  const y = (pdfHeight - finalHeight) / 2;

  // Add title
  pdf.setFontSize(16);
  pdf.text('Financial Report Chart', pdfWidth / 2, 20, { align: 'center' });
  
  // Add chart image
  pdf.addImage(imgData, 'PNG', x, y + 10, finalWidth, finalHeight - 20);
  
  // Add timestamp
  pdf.setFontSize(10);
  pdf.text(
    `Generated on ${new Date().toLocaleString()}`,
    pdfWidth / 2,
    pdfHeight - 10,
    { align: 'center' }
  );

  // Save PDF
  pdf.save(`${filename}.pdf`);
};

// Export chart data as CSV
export const exportChartDataAsCSV = (
  data: any,
  chartType: 'networth' | 'income-expenses' | 'categories' | 'balance-history',
  options: ExportOptions = {}
): void => {
  const { filename = 'chart-data' } = options;
  
  let csvContent = '';
  
  switch (chartType) {
    case 'networth':
      csvContent = 'Date,Net Worth,Currency\n';
      data.forEach((point: any) => {
        csvContent += `${point.date},${point.value},${point.currency_code}\n`;
      });
      break;
      
    case 'income-expenses':
      csvContent = 'Date,Income,Expenses,Currency\n';
      const dates = new Set([
        ...data.income.map((item: any) => item.date),
        ...data.expenses.map((item: any) => item.date),
      ]);
      
      const incomeMap = new Map(data.income.map((item: any) => [item.date, item.amount]));
      const expensesMap = new Map(data.expenses.map((item: any) => [item.date, Math.abs(item.amount)]));
      
      Array.from(dates).sort().forEach(date => {
        const income = incomeMap.get(date) || 0;
        const expenses = expensesMap.get(date) || 0;
        csvContent += `${date},${income},${expenses},USD\n`; // TODO: Use actual currency
      });
      break;
      
    case 'categories':
      csvContent = 'Category,Amount,Percentage\n';
      data.forEach((category: any) => {
        csvContent += `${category.name},${Math.abs(category.amount)},${category.percentage}\n`;
      });
      break;
      
    case 'balance-history':
      csvContent = 'Account,Date,Balance\n';
      data.forEach((account: any) => {
        account.history.forEach((point: any) => {
          csvContent += `${account.name},${point.date},${point.balance}\n`;
        });
      });
      break;
      
    default:
      throw new Error(`Unsupported chart type: ${chartType}`);
  }

  // Create download link
  const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = `${filename}.csv`;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(url);
};

// Export chart container as PDF (including surrounding elements)
export const exportChartContainerAsPDF = async (
  containerRef: React.RefObject<HTMLDivElement>,
  options: ExportOptions = {}
): Promise<void> => {
  if (!containerRef.current) {
    throw new Error('Container reference is not available');
  }

  const { filename = 'chart-report' } = options;

  // Use html2canvas to capture the entire container
  const canvas = await html2canvas(containerRef.current, {
    backgroundColor: 'white',
    scale: 2, // Higher quality
    useCORS: true,
    allowTaint: true,
  });

  const imgData = canvas.toDataURL('image/png');

  // Create PDF
  const pdf = new jsPDF({
    orientation: 'portrait',
    unit: 'mm',
    format: 'a4',
  });

  const pdfWidth = pdf.internal.pageSize.getWidth();
  const pdfHeight = pdf.internal.pageSize.getHeight();
  const imgWidth = canvas.width;
  const imgHeight = canvas.height;
  
  const ratio = Math.min(pdfWidth / imgWidth, pdfHeight / imgHeight);
  const finalWidth = imgWidth * ratio;
  const finalHeight = imgHeight * ratio;
  
  const x = (pdfWidth - finalWidth) / 2;
  const y = (pdfHeight - finalHeight) / 2;

  pdf.addImage(imgData, 'PNG', x, y, finalWidth, finalHeight);
  pdf.save(`${filename}.pdf`);
};

// Print chart
export const printChart = (chartRef: React.RefObject<Chart>): void => {
  if (!chartRef.current) {
    throw new Error('Chart reference is not available');
  }

  const canvas = chartRef.current.canvas;
  const dataURL = canvas.toDataURL('image/png');

  // Create a new window for printing
  const printWindow = window.open('', '_blank');
  if (!printWindow) {
    throw new Error('Failed to open print window');
  }

  printWindow.document.write(`
    <html>
      <head>
        <title>Chart Print</title>
        <style>
          body {
            margin: 0;
            padding: 20px;
            display: flex;
            justify-content: center;
            align-items: center;
            min-height: 100vh;
          }
          img {
            max-width: 100%;
            max-height: 100%;
            box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
          }
          @media print {
            body { padding: 0; }
            img { box-shadow: none; }
          }
        </style>
      </head>
      <body>
        <img src="${dataURL}" alt="Chart" />
      </body>
    </html>
  `);

  printWindow.document.close();
  printWindow.focus();
  
  // Wait for image to load before printing
  setTimeout(() => {
    printWindow.print();
    printWindow.close();
  }, 500);
};